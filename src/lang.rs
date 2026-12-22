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

use serde::Serializer;
use std::borrow::Cow;
use std::ffi::OsStr;
use std::fmt;
use std::path::Path;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Language {
    Ada,
    AppleScript,
    Assembly,
    Astro,
    C,
    Clojure,
    ClojureScript,
    CMake,
    Cobol,
    CoffeeScript,
    Cpp,
    CSharp,
    Css,
    //D,
    Dart,
    Dockerfile,
    Elixir,
    Elm,
    Erlang,
    Fortran,
    FSharp,
    Go,
    GraphQl,
    Groovy,
    Hail,
    Handlebars,
    Haskell,
    Hcl,
    Html,
    Java,
    JavaScript,
    Json,
    Julia,
    Just,
    Kotlin,
    Less,
    Lua,
    Makefile,
    Markdown,
    Mdx,
    Mustache,
    Nix,
    ObjectiveC,
    OCaml,
    Pascal,
    Perl,
    Php,
    PowerShell,
    Prolog,
    ProtocolBuffer,
    Python,
    R,
    Racket,
    Rhai,
    ReasonMl,
    Ruby,
    Rust,
    Sass,
    Scala,
    Scheme,
    Shell,
    Solidity,
    Sql,
    Starlark,
    Stylus,
    Svelte,
    Swift,
    Toml,
    TypeScript,
    VisualBasic,
    Vue,
    WebAssembly,
    Xml,
    Yaml,
    Zig,
}

impl Language {
    pub fn as_str(&self) -> &'static str {
        match self {
            Language::Ada => "Ada",
            Language::AppleScript => "AppleScript",
            Language::Assembly => "Assembly",
            Language::Astro => "Astro",
            Language::C => "C",
            Language::Clojure => "Clojure",
            Language::ClojureScript => "ClojureScript",
            Language::CMake => "CMake",
            Language::Cobol => "COBOL",
            Language::CoffeeScript => "CoffeeScript",
            Language::Cpp => "C++",
            Language::CSharp => "C#",
            Language::Css => "CSS",
            //Language::D => "D",
            Language::Dart => "Dart",
            Language::Dockerfile => "Dockerfile",
            Language::Elixir => "Elixir",
            Language::Elm => "Elm",
            Language::Erlang => "Erlang",
            Language::Fortran => "Fortran",
            Language::FSharp => "F#",
            Language::Go => "Go",
            Language::GraphQl => "GraphQL",
            Language::Groovy => "Groovy",
            Language::Hail => "Hail",
            Language::Handlebars => "Handlebars",
            Language::Haskell => "Haskell",
            Language::Hcl => "HCL",
            Language::Html => "HTML",
            Language::Java => "Java",
            Language::JavaScript => "JavaScript",
            Language::Json => "JSON",
            Language::Julia => "Julia",
            Language::Just => "Just",
            Language::Kotlin => "Kotlin",
            Language::Less => "LESS",
            Language::Lua => "Lua",
            Language::Makefile => "Makefile",
            Language::Markdown => "Markdown",
            Language::Mdx => "MDX",
            Language::Mustache => "Mustache",
            Language::Nix => "Nix",
            Language::ObjectiveC => "Objective-C",
            Language::OCaml => "OCaml",
            Language::Pascal => "Pascal",
            Language::Perl => "Perl",
            Language::Php => "PHP",
            Language::PowerShell => "PowerShell",
            Language::Prolog => "Prolog",
            Language::ProtocolBuffer => "ProtocolBuffer",
            Language::Python => "Python",
            Language::R => "R",
            Language::Racket => "Racket",
            Language::Rhai => "Rhai",
            Language::ReasonMl => "ReasonML",
            Language::Ruby => "Ruby",
            Language::Rust => "Rust",
            Language::Sass => "SASS",
            Language::Scala => "Scala",
            Language::Scheme => "Scheme",
            Language::Shell => "Shell",
            Language::Solidity => "Solidity",
            Language::Sql => "SQL",
            Language::Starlark => "Starlark",
            Language::Stylus => "Stylus",
            Language::Svelte => "Svelte",
            Language::Swift => "Swift",
            Language::Toml => "TOML",
            Language::TypeScript => "TypeScript",
            Language::VisualBasic => "Visual Basic",
            Language::Vue => "Vue",
            Language::WebAssembly => "WebAssembly",
            Language::Xml => "XML",
            Language::Yaml => "YAML",
            Language::Zig => "Zig",
        }
    }
}

impl serde::Serialize for Language {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Return the language of a file, or `None` if the language is not known.
///
/// A known file name, such as `Makefile`, has priority over the extension.
/// File names are case-sensitive. Extensions are not.
pub fn from_path(path: &Path) -> Option<Language> {
    let name = path.file_name().and_then(OsStr::to_str);
    if let Some(language) = name.and_then(from_file_name) {
        return Some(language);
    }
    let ext = path.extension()?.to_str()?;
    from_extension(&ext_to_lowercase(ext))
}

fn from_file_name(name: &str) -> Option<Language> {
    Some(match name {
        "CMakeLists.txt" => Language::CMake,
        "Containerfile" | "Dockerfile" | "dockerfile" => Language::Dockerfile,
        "GNUmakefile" | "Makefile" | "makefile" => Language::Makefile,
        "Gemfile" | "Rakefile" | "rakefile" => Language::Ruby,
        ".justfile" | "Justfile" | "justfile" => Language::Just,
        _ => return None,
    })
}

fn from_extension(ext: &str) -> Option<Language> {
    Some(match ext {
        "adb" => Language::Ada,
        "ads" => Language::Ada,
        "applescript" => Language::AppleScript,
        "asm" => Language::Assembly,
        "astro" => Language::Astro,
        "bash" => Language::Shell,
        "bazel" => Language::Starlark,
        "bzl" => Language::Starlark,
        "c" => Language::C,
        "c++" => Language::Cpp,
        "cbl" => Language::Cobol,
        "cc" => Language::Cpp,
        "cjs" => Language::JavaScript,
        "clj" => Language::Clojure,
        "cljc" => Language::Clojure,
        "cljs" => Language::ClojureScript,
        "cmake" => Language::CMake,
        "cob" => Language::Cobol,
        "coffee" => Language::CoffeeScript,
        "cpp" => Language::Cpp,
        "cppm" => Language::Cpp,
        "cpy" => Language::Cobol,
        "cs" => Language::CSharp,
        "css" => Language::Css,
        "cts" => Language::TypeScript,
        "cxx" => Language::Cpp,
        //"d" => Language::D,
        "dart" => Language::Dart,
        "dockerfile" => Language::Dockerfile,
        "edn" => Language::Clojure,
        "elm" => Language::Elm,
        "erl" => Language::Erlang,
        "ex" => Language::Elixir,
        "exs" => Language::Elixir,
        "f" => Language::Fortran,
        "f03" => Language::Fortran,
        "f08" => Language::Fortran,
        "f90" => Language::Fortran,
        "f95" => Language::Fortran,
        "for" => Language::Fortran,
        "fs" => Language::FSharp,
        "fsi" => Language::FSharp,
        "fsx" => Language::FSharp,
        "gemspec" => Language::Ruby,
        "go" => Language::Go,
        "gql" => Language::GraphQl,
        "graphql" => Language::GraphQl,
        "groovy" => Language::Groovy,
        "gsh" => Language::Groovy,
        "gvy" => Language::Groovy,
        "gy" => Language::Groovy,
        "h" => Language::C,
        "h++" => Language::Cpp,
        "hail" => Language::Hail,
        "handlebars" => Language::Handlebars,
        "hbs" => Language::Handlebars,
        "hcl" => Language::Hcl,
        "hh" => Language::Cpp,
        "hpp" => Language::Cpp,
        "hrl" => Language::Erlang,
        "hs" => Language::Haskell,
        "htm" => Language::Html,
        "html" => Language::Html,
        "hxx" => Language::Cpp,
        "inc" => Language::Pascal,
        "ipp" => Language::Cpp,
        "ixx" => Language::Cpp,
        "java" => Language::Java,
        "jl" => Language::Julia,
        "js" => Language::JavaScript,
        "json" => Language::Json,
        "json5" => Language::Json,
        "jsonc" => Language::Json,
        "jsx" => Language::JavaScript,
        "just" => Language::Just,
        "ksh" => Language::Shell,
        "kt" => Language::Kotlin,
        "kts" => Language::Kotlin,
        "less" => Language::Less,
        "lhs" => Language::Haskell,
        "lua" => Language::Lua,
        "m" => Language::ObjectiveC,
        "markdown" => Language::Markdown,
        "md" => Language::Markdown,
        "mdx" => Language::Mdx,
        "mjs" => Language::JavaScript,
        "mk" => Language::Makefile,
        "ml" => Language::OCaml,
        "mli" => Language::OCaml,
        "mm" => Language::ObjectiveC,
        "mts" => Language::TypeScript,
        "mustache" => Language::Mustache,
        "nix" => Language::Nix,
        "p" => Language::Prolog,
        "pas" => Language::Pascal,
        "php" => Language::Php,
        "pl" => Language::Perl,
        "pm" => Language::Perl,
        "pp" => Language::Pascal,
        "pro" => Language::Prolog,
        "proto" => Language::ProtocolBuffer,
        "ps1" => Language::PowerShell,
        "psd1" => Language::PowerShell,
        "psm1" => Language::PowerShell,
        "py" => Language::Python,
        "pyi" => Language::Python,
        "pyw" => Language::Python,
        "r" => Language::R,
        "rake" => Language::Ruby,
        "rb" => Language::Ruby,
        "re" => Language::ReasonMl,
        "rhai" => Language::Rhai,
        "rkt" => Language::Racket,
        "rs" => Language::Rust,
        "s" => Language::Assembly,
        "sass" => Language::Sass,
        "sbt" => Language::Scala,
        "scala" => Language::Scala,
        "scm" => Language::Scheme,
        "scpt" => Language::AppleScript,
        "scptd" => Language::AppleScript,
        "scss" => Language::Sass,
        "sh" => Language::Shell,
        "sol" => Language::Solidity,
        "sql" => Language::Sql,
        "ss" => Language::Scheme,
        "styl" => Language::Stylus,
        "svelte" => Language::Svelte,
        "swift" => Language::Swift,
        "tf" => Language::Hcl,
        "tfvars" => Language::Hcl,
        "toml" => Language::Toml,
        "tpp" => Language::Cpp,
        "ts" => Language::TypeScript,
        "tsx" => Language::TypeScript,
        "vb" => Language::VisualBasic,
        "vue" => Language::Vue,
        "wat" => Language::WebAssembly,
        "xml" => Language::Xml,
        "yaml" => Language::Yaml,
        "yml" => Language::Yaml,
        "zig" => Language::Zig,
        "zsh" => Language::Shell,
        _ => return None,
    })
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

#[cfg(test)]
mod tests {
    use super::*;

    fn language(path: &str) -> Option<Language> {
        from_path(Path::new(path))
    }

    #[test]
    fn test_from_path_extension() {
        assert_eq!(language("src/main.rs"), Some(Language::Rust));
        assert_eq!(language("MAIN.RS"), Some(Language::Rust));
        assert_eq!(language("lib.c++"), Some(Language::Cpp));
        assert_eq!(language("main.tf"), Some(Language::Hcl));
        assert_eq!(language("notes.txt"), None);
        assert_eq!(language("LICENSE"), None);
        assert_eq!(language("rs"), None);
        assert_eq!(language(".rs"), None);
    }

    #[test]
    fn test_from_path_file_name() {
        assert_eq!(language("a/Makefile"), Some(Language::Makefile));
        assert_eq!(language("Dockerfile"), Some(Language::Dockerfile));
        assert_eq!(language("dev.dockerfile"), Some(Language::Dockerfile));
        assert_eq!(language(".justfile"), Some(Language::Just));
        assert_eq!(language("Gemfile"), Some(Language::Ruby));
        // The file name has priority over the extension.
        assert_eq!(language("CMakeLists.txt"), Some(Language::CMake));
        // Only the last path component is a file name.
        assert_eq!(language("Makefile/notes.txt"), None);
    }

    #[cfg(unix)]
    #[test]
    fn test_from_path_non_utf8_name() {
        use std::os::unix::ffi::OsStrExt;

        let path = Path::new(OsStr::from_bytes(b"\xff.rs"));
        assert_eq!(from_path(path), Some(Language::Rust));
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
}
