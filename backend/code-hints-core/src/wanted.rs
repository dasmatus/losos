//! Which files of a repository a language server is given.

/// The languages with a server that runs in a browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speaks {
    Rust,
    /// TypeScript, and JavaScript with it.
    Script,
    Python,
}

impl Speaks {
    /// The language of an address like `…/sources/{commit}/rust`.
    #[must_use]
    pub fn read(word: &str) -> Option<Speaks> {
        match word {
            "rust" => Some(Speaks::Rust),
            "script" => Some(Speaks::Script),
            "python" => Some(Speaks::Python),
            _ => None,
        }
    }

    /// The names of the files its server reads, with one `*` at most: the
    /// code, and the few files that say how it hangs together.
    #[must_use]
    pub fn names(self) -> &'static [&'static str] {
        match self {
            Speaks::Rust => &["*.rs", "Cargo.toml"],
            Speaks::Script => &[
                "*.ts",
                "*.tsx",
                "*.mts",
                "*.cts",
                "*.js",
                "*.jsx",
                "*.mjs",
                "*.cjs",
                "package.json",
                "tsconfig*.json",
                "jsconfig.json",
            ],
            Speaks::Python => &["*.py", "*.pyi", "pyproject.toml", "pyrightconfig.json"],
        }
    }

    /// Whether the file at `path` has the name `pattern`.
    #[must_use]
    pub fn is_named(path: &str, pattern: &str) -> bool {
        let name = path.rsplit('/').next().unwrap_or(path);
        match pattern.split_once('*') {
            Some((start, end)) => name
                .strip_prefix(start)
                .is_some_and(|rest| rest.ends_with(end)),
            None => name == pattern,
        }
    }

    /// Whether its server is given the file at `path`.
    #[must_use]
    pub fn reads(self, path: &str) -> bool {
        self.names()
            .iter()
            .any(|pattern| Self::is_named(path, pattern))
    }
}

#[cfg(test)]
mod tests;
