//! Which files a check's result depends on, and which checks may
//! be replayed at all.

use speedrun_core::check::CheckJob;
use speedrun_core::tree::FileMap;

/// Test-execution results are never replayed: they can depend on
/// time, randomness and the network. Warm cargo target dirs still
/// make the rerun compile-cheap; lint/fmt/clippy-class jobs (the
/// deterministic ones) are the cacheable kind.
pub(crate) fn cacheable(job: &CheckJob) -> bool {
    let base = job.id.split(':').next().unwrap_or(&job.id);
    !matches!(
        base,
        "rust-test" | "go-test" | "make-test" | "python-pytest" | "js-test"
    )
}

fn ext_of(p: &str) -> Option<&str> {
    p.rsplit('/')
        .next()
        .and_then(|n| n.rsplit_once('.'))
        .map(|(_, e)| e)
}

fn base_of(p: &str) -> &str {
    p.rsplit('/').next().unwrap_or(p)
}

/// The closed input set a job's result depends on. For suite jobs
/// that is every relevant file in the package (not just the latest
/// snapshot's changes — a test depends on unchanged files too, and
/// keying on changes alone goes stale the commit after next). For
/// file-argument jobs (ruff on named files, shellcheck, nixfmt) it
/// is exactly the files named in argv, plus their config.
pub(crate) fn relevant_files(job: &CheckJob, changed: &[String], all: &FileMap) -> Vec<String> {
    let base = job.id.split(':').next().unwrap_or(&job.id).to_string();
    let prefix: Option<String> = job.cwd.as_ref().map(|d| format!("{d}/"));
    let in_scope = |p: &str| match &prefix {
        Some(pfx) => p.starts_with(pfx.as_str()),
        None => true,
    };
    let has_ext = |p: &str, exts: &[&str]| {
        ext_of(p).is_some_and(|e| exts.iter().any(|x| e.eq_ignore_ascii_case(x)))
    };
    let scoped = || {
        all.keys()
            .filter(|p| in_scope(p))
            .cloned()
            .collect::<Vec<String>>()
    };
    let arg_files: Vec<String> = job
        .args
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
                            base_of(p),
                            "Cargo.toml" | "Cargo.lock" | "rust-toolchain.toml"
                        )
                })
                .collect();
            // Workspace manifests and shared config anywhere above:
            // they steer the build without living in the package.
            for p in all.keys() {
                if (matches!(
                    base_of(p),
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
            .filter(|p| has_ext(p, &["py", "pyi"]) || base_of(p) == "pyproject.toml")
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
                if base_of(p) == "pyproject.toml" && !v.contains(p) {
                    v.push(p.clone());
                }
            }
            v
        }
        x if x.starts_with("js-") => scoped(),
        "go-test" | "go-vet" => scoped()
            .into_iter()
            .filter(|p| has_ext(p, &["go"]) || matches!(base_of(p), "go.mod" | "go.sum"))
            .collect(),
        "nix-flake-check" => all
            .keys()
            .filter(|p| has_ext(p, &["nix"]) || matches!(base_of(p), "flake.nix" | "flake.lock"))
            .cloned()
            .collect(),
        "make-test" => scoped(),
        _ => changed.iter().filter(|p| in_scope(p)).cloned().collect(),
    };
    out.sort();
    out.dedup();
    out
}
