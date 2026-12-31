//! The file name extensions of each kind, in small letters.

use super::Kind;

impl Kind {
    /// Text people write, and the formats read as it.
    pub(super) fn plain() -> &'static [&'static str] {
        &[
            "txt",
            "text",
            "md",
            "markdown",
            "mdx",
            "rst",
            "org",
            "adoc",
            "asciidoc",
            "tex",
            "bib",
            "csv",
            "tsv",
            "json",
            "jsonl",
            "ndjson",
            "yaml",
            "yml",
            "toml",
            "ini",
            "cfg",
            "conf",
            "env",
            "properties",
            "log",
            "srt",
            "vtt",
            "ics",
            "vcf",
            "eml",
        ]
    }

    /// Source code and what goes with it.
    pub(super) fn code() -> &'static [&'static str] {
        &[
            "css",
            "scss",
            "sass",
            "less",
            "js",
            "mjs",
            "cjs",
            "ts",
            "mts",
            "cts",
            "tsx",
            "jsx",
            "vue",
            "svelte",
            "py",
            "rb",
            "php",
            "pl",
            "lua",
            "sh",
            "bash",
            "zsh",
            "fish",
            "ps1",
            "bat",
            "nix",
            "rs",
            "go",
            "c",
            "h",
            "cc",
            "cpp",
            "hpp",
            "cxx",
            "java",
            "kt",
            "kts",
            "swift",
            "scala",
            "cs",
            "fs",
            "dart",
            "r",
            "jl",
            "sql",
            "graphql",
            "proto",
            "gradle",
            "cmake",
            "mk",
            "dockerfile",
            "patch",
            "diff",
        ]
    }

    /// Markup, whose tags are taken out.
    pub(super) fn markup() -> &'static [&'static str] {
        &[
            "html", "htm", "xhtml", "xml", "fodt", "fods", "fodp", "fodg",
        ]
    }

    /// `OpenDocument`.
    pub(super) fn odf() -> &'static [&'static str] {
        &["odt", "ods", "odp", "odg", "ott", "ots", "otp", "otg"]
    }

    /// Word.
    pub(super) fn docx() -> &'static [&'static str] {
        &["docx", "docm", "dotx", "dotm"]
    }

    /// Excel.
    pub(super) fn xlsx() -> &'static [&'static str] {
        &["xlsx", "xlsm", "xltx", "xltm"]
    }

    /// `PowerPoint`.
    pub(super) fn pptx() -> &'static [&'static str] {
        &["pptx", "pptm", "potx", "potm"]
    }

    /// LosOS's own packed documents.
    pub(super) fn packed() -> &'static [&'static str] {
        &["paperx", "slidesx", "tmpltx", "canvasx"]
    }

    /// Pictures, sound, video, archives and other files without text.
    pub(super) fn skip() -> &'static [&'static str] {
        &[
            "jpg", "jpeg", "png", "gif", "webp", "heic", "heif", "avif", "bmp", "tif", "tiff",
            "raw", "cr2", "cr3", "nef", "arw", "dng", "psd", "xcf", "ico", "icns", "svg", "svgz",
            "mp3", "m4a", "flac", "wav", "ogg", "oga", "opus", "aac", "wma", "mp4", "m4v", "mov",
            "mkv", "webm", "avi", "wmv", "mpg", "mpeg", "3gp", "zip", "tar", "gz", "tgz", "bz2",
            "xz", "zst", "7z", "rar", "iso", "img", "dmg", "qcow2", "vmdk", "exe", "dll", "so",
            "o", "a", "bin", "class", "jar", "apk", "deb", "rpm", "woff", "woff2", "ttf", "otf",
            "eot", "sqlite", "db", "kdbx", "gpg", "pgp", "age", "doc", "xls", "ppt", "part",
            "epub", "mobi",
        ]
    }
}
