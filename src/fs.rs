// The MIT License (MIT)
//
// Copyright (c) 2022 Ryan Fowler
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// copies of the Software, and to permit persons to whom the Software is
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.

use crossbeam::channel::{Sender, unbounded};
use ignore::{DirEntry, WalkBuilder, WalkState};
use regex::Regex;
use rustc_hash::FxHashMap;
use std::borrow::Cow;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;
use std::sync::Arc;

use crate::cli;
use crate::lang;

/// The size of the read buffer of each thread.
///
/// Keep this well below 128 KiB, the default `mmap` threshold of glibc. Larger
/// buffers were slower in benchmarks, although they need fewer `read` calls.
const READ_BUFFER_SIZE: usize = 64 * 1024;

pub fn visit_path_parallel(
    path: &Path,
    exclude_patterns: &[String],
) -> Result<Vec<cli::LangOut>, String> {
    let compiled_patterns = compile_exclude_patterns(exclude_patterns)?;
    let (ch_s, ch_r) = unbounded();

    WalkBuilder::new(path)
        .threads(std::thread::available_parallelism().map_or(1, |v| v.get()))
        .build_parallel()
        .run(|| {
            let patterns = Arc::clone(&compiled_patterns);
            let mut buf = vec![0u8; READ_BUFFER_SIZE].into_boxed_slice();
            let mut map = Map {
                s: ch_s.clone(),
                map: FxHashMap::default(),
            };
            Box::new(move |result| {
                let Ok(entry) = result else {
                    eprintln!("Error: {}", result.unwrap_err());
                    return WalkState::Continue;
                };
                let path = entry.path();
                if should_exclude_path(path, &patterns) {
                    return WalkState::Skip;
                }
                if is_dir(&entry) {
                    return WalkState::Continue;
                }
                let Some(ext) = path.extension() else {
                    return WalkState::Continue;
                };
                let Some(ext_str) = ext.to_str() else {
                    return WalkState::Continue;
                };
                let lower_ext = ext_to_lowercase(ext_str);
                let Some(language) = lang::get_language(&lower_ext) else {
                    return WalkState::Continue;
                };
                match lines_in_file(path, &mut buf) {
                    Ok(lines) => {
                        let counter = map.map.entry(language).or_insert_with(LangResult::new);
                        counter.file_cnt += 1;
                        counter.line_cnt += lines;
                    }
                    Err(err) => {
                        eprintln!("Error: {:?}: {}", path, err);
                    }
                }
                WalkState::Continue
            })
        });
    drop(ch_s);

    let mut langs = FxHashMap::default();
    for m in ch_r.iter() {
        for (&key, val) in m.iter() {
            let l = langs.entry(key).or_insert_with(LangResult::new);
            l.file_cnt += val.file_cnt;
            l.line_cnt += val.line_cnt;
        }
    }
    Ok(map_to_vec(langs))
}

/// Report whether an entry is a directory, or a symlink to a directory.
///
/// The directory listing already gives the type of most entries. Only a symlink,
/// or an entry of unknown type, needs a `stat` call.
fn is_dir(entry: &DirEntry) -> bool {
    match entry.file_type() {
        Some(file_type) if !file_type.is_symlink() => file_type.is_dir(),
        _ => entry.path().is_dir(),
    }
}

fn lines_in_file(path: &Path, buf: &mut [u8]) -> io::Result<u64> {
    let file = File::open(path)?;
    lines_in_reader(file, buf)
}

fn lines_in_reader(mut input: impl Read, buf: &mut [u8]) -> io::Result<u64> {
    let mut cnt = 0;
    let mut ends_with_newline: Option<bool> = None;
    loop {
        let n = input.read(buf)?;
        if n == 0 {
            if let Some(false) = ends_with_newline {
                cnt += 1;
            }
            return Ok(cnt as u64);
        }

        cnt += bytecount::count(&buf[0..n], b'\n');
        ends_with_newline = Some(buf[n - 1] == b'\n');
    }
}

fn compile_exclude_patterns(patterns: &[String]) -> Result<Arc<[Regex]>, String> {
    let mut compiled = Vec::with_capacity(patterns.len());

    for pattern in patterns {
        match Regex::new(pattern) {
            Ok(regex) => compiled.push(regex),
            Err(e) => {
                return Err(format!("Invalid regex pattern '{pattern}': {e}"));
            }
        }
    }

    Ok(compiled.into())
}

fn should_exclude_path(path: &Path, exclude_patterns: &[Regex]) -> bool {
    let Some(file_name) = path.file_name() else {
        return false;
    };
    // Non-UTF-8 filenames are not excluded; to_string_lossy() would have produced
    // replacement characters that make regex matching unreliable and misleading.
    let Some(file_name) = file_name.to_str() else {
        return false;
    };
    exclude_patterns.iter().any(|p| p.is_match(file_name))
}

/// Convert an extension to lowercase, only allocating when uppercase bytes are present.
/// Most extensions are already lowercase, so this avoids allocation in the common case.
fn ext_to_lowercase<'a>(s: &'a str) -> Cow<'a, str> {
    for b in s.bytes() {
        if b.is_ascii_uppercase() {
            return Cow::Owned(s.to_ascii_lowercase());
        }
    }
    Cow::Borrowed(s)
}

fn map_to_vec(map: FxHashMap<lang::Language, LangResult>) -> Vec<cli::LangOut> {
    let mut langs: Vec<_> = map
        .into_iter()
        .map(|(key, val)| cli::LangOut {
            language: key,
            num_files: val.file_cnt,
            num_lines: val.line_cnt,
        })
        .collect();
    langs.sort_unstable_by(|a, b| a.num_lines.cmp(&b.num_lines).reverse());
    langs
}

struct Map {
    s: Sender<FxHashMap<lang::Language, LangResult>>,
    map: FxHashMap<lang::Language, LangResult>,
}

impl Drop for Map {
    fn drop(&mut self) {
        let _ = self.s.send(std::mem::take(&mut self.map));
    }
}

#[derive(Clone, Copy, Debug)]
struct LangResult {
    file_cnt: u64,
    line_cnt: u64,
}

impl LangResult {
    fn new() -> Self {
        LangResult {
            file_cnt: 0,
            line_cnt: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;
    use std::io::Cursor;
    use std::path::Path;

    use super::{ext_to_lowercase, lines_in_reader, should_exclude_path};

    #[test]
    fn test_empty() {
        let input = "";
        let cursor = Cursor::new(input);
        let mut buf = [0u8; 1 << 10];
        let res = lines_in_reader(cursor, &mut buf).unwrap();
        assert_eq!(res, 0);
    }

    #[test]
    fn test_ends_with_newline() {
        let input = "this\nis\na\ntest\n";
        let cursor = Cursor::new(input);
        let mut buf = [0u8; 1 << 10];
        let res = lines_in_reader(cursor, &mut buf).unwrap();
        assert_eq!(res, 4);
    }

    #[test]
    fn test_ends_with_no_newline() {
        let input = "this\nis\na\ntest";
        let cursor = Cursor::new(input);
        let mut buf = [0u8; 1 << 10];
        let res = lines_in_reader(cursor, &mut buf).unwrap();
        assert_eq!(res, 4);
    }

    #[test]
    fn test_ext_to_lowercase_already_lower() {
        let result = ext_to_lowercase("rs");
        assert!(matches!(result, Cow::Borrowed(_)));
        assert_eq!(result, "rs");
    }

    #[test]
    fn test_ext_to_lowercase_needs_lowering() {
        let result = ext_to_lowercase("RS");
        assert!(matches!(result, Cow::Owned(_)));
        assert_eq!(result, "rs");
    }

    #[test]
    fn test_ext_to_lowercase_empty() {
        let result = ext_to_lowercase("");
        assert!(matches!(result, Cow::Borrowed(_)));
        assert_eq!(result, "");
    }

    #[test]
    fn test_ext_to_lowercase_mixed_case() {
        let result = ext_to_lowercase("Jsx");
        assert!(matches!(result, Cow::Owned(_)));
        assert_eq!(result, "jsx");
    }

    #[test]
    fn test_should_exclude_path_matches() {
        let patterns = vec![regex::Regex::new(r"\.git").unwrap()];
        assert!(should_exclude_path(Path::new(".git"), &patterns));
        assert!(!should_exclude_path(Path::new("main.rs"), &patterns));
    }

    #[test]
    fn test_should_exclude_path_no_filename() {
        let patterns: Vec<regex::Regex> = vec![];
        assert!(!should_exclude_path(Path::new("/"), &patterns));
    }

    /// An empty temporary directory that is removed on drop, also after a panic.
    #[cfg(unix)]
    struct TempDir(std::path::PathBuf);

    #[cfg(unix)]
    impl TempDir {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("lines-{name}-{}", std::process::id()));
            // A killed run with the same process ID can leave files behind.
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).unwrap();
            TempDir(path)
        }
    }

    #[cfg(unix)]
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[cfg(unix)]
    #[test]
    fn test_visit_directories_and_symlinks() {
        use std::os::unix::fs::symlink;

        let temp = TempDir::new("visit");
        let root = &temp.0;
        let dir = root.join("dir.rs");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.rs"), "one\ntwo\n").unwrap();
        symlink(dir.join("a.rs"), root.join("file_link.rs")).unwrap();
        symlink(&dir, root.join("dir_link.rs")).unwrap();

        let langs = super::visit_path_parallel(root, &[]).unwrap();

        // A symlink to a file is counted. A symlink to a directory is not followed.
        assert_eq!(langs.len(), 1);
        assert_eq!(langs[0].num_files, 2);
        assert_eq!(langs[0].num_lines, 4);
    }
}
