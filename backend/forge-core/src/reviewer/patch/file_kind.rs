//! What a file is by its name: its language, and whether anyone reviews it.

/// A file told apart by its path alone.
pub(crate) struct FileKind;

impl FileKind {
    /// What the model is told the file is written in.
    pub(crate) fn language(path: &str) -> &'static str {
        let name = path.rsplit('/').next().unwrap_or(path);
        let ending = name.rsplit_once('.').map_or("", |(_, e)| e);
        match (name, ending.to_ascii_lowercase().as_str()) {
            ("Dockerfile" | "Containerfile", _) => "Dockerfile",
            ("Makefile", _) => "Makefile",
            (_, "rs") => "Rust",
            (_, "py") => "Python",
            (_, "sh" | "bash") => "Shell",
            (_, "ts") => "TypeScript",
            (_, "tsx") => "TypeScript (React)",
            (_, "js" | "mjs" | "cjs") => "JavaScript",
            (_, "jsx") => "JavaScript (React)",
            (_, "nix") => "Nix",
            (_, "go") => "Go",
            (_, "c" | "h") => "C",
            (_, "cc" | "cpp" | "cxx" | "hpp") => "C++",
            (_, "java") => "Java",
            (_, "kt") => "Kotlin",
            (_, "rb") => "Ruby",
            (_, "php") => "PHP",
            (_, "cs") => "C#",
            (_, "swift") => "Swift",
            (_, "sql") => "SQL",
            (_, "html") => "HTML",
            (_, "css") => "CSS",
            (_, "yml" | "yaml") => "YAML",
            (_, "toml") => "TOML",
            (_, "json") => "JSON",
            (_, "md") => "Markdown",
            _ => "code",
        }
    }

    /// Files the reviewer leaves alone: what tools write (lock files, minified and
    /// generated code), what is not code, and what nobody reads line by line.
    pub(crate) fn skipped(path: &str) -> bool {
        let names = [
            "cargo.lock",
            "package-lock.json",
            "yarn.lock",
            "pnpm-lock.yaml",
            "flake.lock",
            "go.sum",
            "poetry.lock",
            "composer.lock",
            "gemfile.lock",
            "devenv.lock",
        ];
        let endings = [
            ".min.js", ".min.css", ".map", ".svg", ".png", ".jpg", ".jpeg", ".gif", ".webp",
            ".ico", ".pdf", ".woff", ".woff2", ".lock", ".snap", ".pb.go",
        ];
        let name = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
        names.contains(&name.as_str())
            || endings.iter().any(|e| name.ends_with(e))
            || path.split('/').any(|seg| {
                matches!(
                    seg,
                    "node_modules" | "vendor" | "dist" | "target" | "__snapshots__"
                )
            })
    }
}
