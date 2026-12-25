//! Which files a check's result depends on, and which checks may
//! be replayed at all.

use speedrun_core::check::CheckJob;
use speedrun_core::tree::FileMap;

pub(crate) trait JobFiles {
    /// Test-execution results are never replayed: they can depend on
    /// time, randomness and the network. Warm cargo target dirs still
    /// make the rerun compile-cheap; lint/fmt/clippy-class jobs (the
    /// deterministic ones) are the cacheable kind.
    fn cacheable(&self) -> bool;

    /// The files a job's result depends on: for a suite, every relevant file
    /// of the package (keying on changes alone goes stale); for file-argument
    /// jobs (ruff, shellcheck, nixfmt), the named files plus their config.
    fn relevant_files(&self, changed: &[String], all: &FileMap) -> Vec<String>;
}

impl JobFiles for CheckJob {
    fn cacheable(&self) -> bool {
        let base = self.id().split(':').next().unwrap_or(self.id());
        !matches!(
            base,
            "rust-test" | "go-test" | "make-test" | "python-pytest" | "js-test"
        )
    }

    fn relevant_files(&self, changed: &[String], all: &FileMap) -> Vec<String> {
        let base = self.id().split(':').next().unwrap_or(self.id()).to_string();
        let prefix: Option<String> = self.cwd().as_ref().map(|d| format!("{d}/"));
        let in_scope = |p: &str| match &prefix {
            Some(pfx) => p.starts_with(pfx.as_str()),
            None => true,
        };
        let has_ext = |p: &str, exts: &[&str]| {
            p.ext_of()
                .is_some_and(|e| exts.iter().any(|x| e.eq_ignore_ascii_case(x)))
        };
        let scoped = || {
            all.keys()
                .filter(|p| in_scope(p))
                .cloned()
                .collect::<Vec<String>>()
        };
        let arg_files: Vec<String> = self
            .args()
            .iter()
            .filter(|a| all.contains_key(a.as_str()))
            .cloned()
            .collect();

        let mut out: Vec<String> = match base.as_str() {
            "rust-test" | "rust-clippy" | "rust-fmt" => {
                let mut v: Vec<String> = scoped()
                    .into_iter()
                    .filter(|p| {
                        has_ext(p, &["rs"])
                            || matches!(
                                p.base_of(),
                                "Cargo.toml" | "Cargo.lock" | "rust-toolchain.toml"
                            )
                    })
                    .collect();
                // Workspace manifests and shared config anywhere above:
                // they steer the build without living in the package.
                for p in all.keys() {
                    if (matches!(
                        p.base_of(),
                        "Cargo.toml" | "Cargo.lock" | "rust-toolchain.toml"
                    ) || p.ends_with(".cargo/config.toml"))
                        && !v.contains(p)
                    {
                        v.push(p.clone());
                    }
                }
                v
            }
            "rustfmt" | "nix-fmt" | "shell-shellcheck" => arg_files,
            "python-pytest" => scoped()
                .into_iter()
                .filter(|p| has_ext(p, &["py", "pyi"]) || p.base_of() == "pyproject.toml")
                .collect(),
            "python-ruff" | "python-mypy" => {
                let mut v = if arg_files.is_empty() {
                    scoped()
                        .into_iter()
                        .filter(|p| has_ext(p, &["py", "pyi"]))
                        .collect::<Vec<String>>()
                } else {
                    arg_files
                };
                for p in all.keys() {
                    if p.base_of() == "pyproject.toml" && !v.contains(p) {
                        v.push(p.clone());
                    }
                }
                v
            }
            x if x.starts_with("js-") => scoped(),
            "go-test" | "go-vet" => scoped()
                .into_iter()
                .filter(|p| has_ext(p, &["go"]) || matches!(p.base_of(), "go.mod" | "go.sum"))
                .collect(),
            "nix-flake-check" => all
                .keys()
                .filter(|p| {
                    has_ext(p, &["nix"]) || matches!(p.base_of(), "flake.nix" | "flake.lock")
                })
                .cloned()
                .collect(),
            "make-test" => scoped(),
            _ => changed.iter().filter(|p| in_scope(p)).cloned().collect(),
        };
        out.sort();
        out.dedup();
        out
    }
}

pub(crate) trait PathParts {
    fn ext_of(&self) -> Option<&str>;

    fn base_of(&self) -> &str;
}

impl PathParts for str {
    fn ext_of(&self) -> Option<&str> {
        self.rsplit('/')
            .next()
            .and_then(|n| n.rsplit_once('.'))
            .map(|(_, e)| e)
    }

    fn base_of(&self) -> &str {
        self.rsplit('/').next().unwrap_or(self)
    }
}
