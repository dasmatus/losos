use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::{String, ToString},
    vec::Vec,
};

/// Everything the detector is allowed to know about a worktree,
/// gathered by the CLI (which may touch the filesystem) and judged
/// here (which may not). `manifests` holds manifest paths relative
/// to the tree root (`Cargo.toml`, `backend/package.json`, …);
/// `scripts` holds the root package.json script names for JS (plus
/// Python tool markers), while `package_scripts` and
/// `package_managers` keep sub-package facts keyed by directory so a
/// monorepo checks each package in its own home.
#[derive(Debug, Default, Clone)]
pub struct RepoSignals {
    pub manifests: BTreeSet<String>,
    pub scripts: BTreeSet<String>,
    pub package_manager: Option<String>,
    pub package_scripts: BTreeMap<String, BTreeSet<String>>,
    pub package_managers: BTreeMap<String, String>,
    pub has_tests: bool,
    pub make_targets: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckJob {
    pub id: String,
    pub program: String,
    pub args: Vec<String>,
    /// Directory (relative to the tree root) to run in; `None` is
    /// the root. Monorepos get one job set per package directory.
    pub cwd: Option<String>,
    /// Why this job exists, echoed at info level and in failure
    /// reports: the changed files that made it relevant.
    pub reason: String,
}

fn exts_of(paths: &[String]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for p in paths {
        let name = p.rsplit('/').next().unwrap_or(p);
        if let Some((_, ext)) = name.rsplit_once('.') {
            if !ext.is_empty() && ext.len() <= 10 {
                out.insert(ext.to_lowercase());
            }
        }
    }
    out
}

fn basenames(paths: &[String]) -> BTreeSet<String> {
    paths
        .iter()
        .filter_map(|p| p.rsplit('/').next().map(ToString::to_string))
        .collect()
}

fn files_with_ext(paths: &[String], exts: &[&str]) -> Vec<String> {
    paths
        .iter()
        .filter(|p| {
            p.rsplit('/').next().is_some_and(|name| {
                name.rsplit_once('.')
                    .is_some_and(|(_, e)| exts.iter().any(|x| e.eq_ignore_ascii_case(x)))
            })
        })
        .cloned()
        .collect()
}

fn push_job(jobs: &mut Vec<CheckJob>, j: CheckJob) {
    if !jobs
        .iter()
        .any(|o| o.program == j.program && o.args == j.args && o.cwd == j.cwd)
    {
        jobs.push(j);
    }
}

fn job(id: &str, program: &str, args: &[&str], reason: String) -> CheckJob {
    CheckJob {
        id: id.to_string(),
        program: program.to_string(),
        args: args.iter().map(|s| s.to_string()).collect(),
        cwd: None,
        reason,
    }
}

fn job_in(
    id: String,
    program: &str,
    args: &[&str],
    reason: String,
    cwd: Option<String>,
) -> CheckJob {
    CheckJob {
        id,
        program: program.to_string(),
        args: args.iter().map(|s| s.to_string()).collect(),
        cwd,
        reason,
    }
}

/// Directories (relative, `""` = root) holding manifest `name`.
fn manifest_dirs(signals: &RepoSignals, name: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for m in &signals.manifests {
        if m == name {
            out.insert(String::new());
        } else if let Some(dir) = m.strip_suffix(&format!("/{name}")) {
            out.insert(dir.to_string());
        }
    }
    out
}

/// The longest ancestor directory of `path` (including the root)
/// that holds one of `dirs`; `None` when none does.
fn nearest_dir(path: &str, dirs: &BTreeSet<String>) -> Option<String> {
    if dirs.is_empty() {
        return None;
    }
    let mut parts: Vec<&str> = path.split('/').collect();
    parts.pop(); // the file name itself
    for end in (0..=parts.len()).rev() {
        let cand = parts[..end].join("/");
        if dirs.contains(&cand) {
            return Some(cand);
        }
    }
    None
}

fn scoped_id(base: &str, dir: &str) -> String {
    if dir.is_empty() {
        base.to_string()
    } else {
        alloc::format!("{base}:{dir}")
    }
}

/// Group `files` by their nearest manifest directory. Files with no
/// manifest ancestor land under `None`.
fn group_by_manifest(
    files: &[String],
    dirs: &BTreeSet<String>,
) -> BTreeMap<Option<String>, Vec<String>> {
    let mut out: BTreeMap<Option<String>, Vec<String>> = BTreeMap::new();
    for f in files {
        // Root-manifest files and manifest-less files share the None
        // group; callers that must tell them apart check `dirs`.
        let group = match nearest_dir(f, dirs) {
            Some(d) if !d.is_empty() => Some(d),
            _ => None,
        };
        out.entry(group).or_default().push(f.clone());
    }
    out
}

/// Pick the test/lint jobs relevant to `changed`, and only those.
///
/// Relevance is intersection: a language runs only if a changed file
/// belongs to it (or its manifest changed), and in a monorepo only
/// the packages containing changed files run, each in its own
/// directory. An empty change set runs nothing, which is what makes
/// `speedrun check` on a clean tree free. Order is fixed (rust,
/// python, js, go, nix, shell, c) so output and cache keys are
/// stable across runs.
pub fn detect(signals: &RepoSignals, changed: &[String]) -> Vec<CheckJob> {
    if changed.is_empty() {
        return Vec::new();
    }
    let changed_exts = exts_of(changed);
    let changed_names = basenames(changed);
    let any_ext = |exts: &[&str]| changed_exts.iter().any(|e| exts.contains(&e.as_str()));
    let mut jobs: Vec<CheckJob> = Vec::new();

    // Rust, per Cargo package containing a changed .rs file (or a
    // changed Cargo.toml).
    if any_ext(&["rs"]) || changed_names.contains("Cargo.toml") {
        let dirs = manifest_dirs(signals, "Cargo.toml");
        let mut groups = group_by_manifest(&files_with_ext(changed, &["rs"]), &dirs);
        if groups.is_empty() {
            for p in changed.iter().filter(|p| p.ends_with("Cargo.toml")) {
                let dir = p.rsplit_once('/').map(|(d, _)| d.to_string());
                groups.entry(dir).or_default();
            }
        }
        let has_root_manifest = dirs.contains("");
        for (cwd, files) in &groups {
            let in_package = cwd.is_some() || has_root_manifest;
            let dir_name = cwd.clone().unwrap_or_default();
            if in_package {
                let id = |b: &str| scoped_id(b, &dir_name);
                push_job(
                    &mut jobs,
                    job_in(
                        id("rust-test"),
                        "cargo",
                        &["test"],
                        "Rust sources changed".into(),
                        cwd.clone(),
                    ),
                );
                push_job(
                    &mut jobs,
                    job_in(
                        id("rust-clippy"),
                        "cargo",
                        &["clippy", "--all-targets", "--", "-D", "warnings"],
                        "Rust sources changed".into(),
                        cwd.clone(),
                    ),
                );
                push_job(
                    &mut jobs,
                    job_in(
                        id("rust-fmt"),
                        "cargo",
                        &["fmt", "--check"],
                        "Rust sources changed".into(),
                        cwd.clone(),
                    ),
                );
            } else if !files.is_empty() {
                let mut args: Vec<String> = alloc::vec!["--check".to_string()];
                args.extend(files.iter().cloned());
                jobs.push(CheckJob {
                    id: "rustfmt".into(),
                    program: "rustfmt".into(),
                    args,
                    cwd: None,
                    reason: "Rust sources changed (no Cargo.toml)".into(),
                });
            }
        }
    }

    // Python
    if any_ext(&["py", "pyi"]) || changed_names.contains("pyproject.toml") {
        let py = files_with_ext(changed, &["py", "pyi"]);
        if signals.scripts.contains("pytest") || signals.has_tests {
            push_job(
                &mut jobs,
                job(
                    "python-pytest",
                    "python3",
                    &["-m", "pytest", "-q"],
                    "Python sources changed".into(),
                ),
            );
        }
        if signals.scripts.contains("ruff") {
            let mut args: Vec<String> = alloc::vec!["check".to_string()];
            if py.is_empty() {
                args.push(".".into());
            } else {
                args.extend(py.iter().cloned());
            }
            jobs.push(CheckJob {
                id: "python-ruff".into(),
                program: "ruff".into(),
                args,
                cwd: None,
                reason: "Python sources changed".into(),
            });
        }
        if signals.scripts.contains("mypy") && !py.is_empty() {
            let mut args: Vec<String> = alloc::vec!["-m".to_string(), "mypy".to_string()];
            args.extend(py.iter().cloned());
            jobs.push(CheckJob {
                id: "python-mypy".into(),
                program: "python3".into(),
                args,
                cwd: None,
                reason: "Python sources changed".into(),
            });
        }
    }

    // JavaScript / TypeScript, per package containing a changed
    // JS/TS file (or a changed package.json).
    if any_ext(&["js", "jsx", "ts", "tsx", "mjs", "cjs", "mts", "cts"])
        || changed_names.contains("package.json")
    {
        let dirs = manifest_dirs(signals, "package.json");
        let js_files = files_with_ext(
            changed,
            &["js", "jsx", "ts", "tsx", "mjs", "cjs", "mts", "cts"],
        );
        let mut groups = group_by_manifest(&js_files, &dirs);
        if groups.is_empty() {
            for p in changed.iter().filter(|p| p.ends_with("package.json")) {
                let dir = p.rsplit_once('/').map(|(d, _)| d.to_string());
                groups.entry(dir).or_default();
            }
        }
        for cwd in groups.keys() {
            let dir_name = cwd.clone().unwrap_or_default();
            if !dirs.contains(&dir_name) {
                continue;
            }
            let scripts = signals
                .package_scripts
                .get(&dir_name)
                .unwrap_or(&signals.scripts);
            let pm = signals
                .package_managers
                .get(&dir_name)
                .or(signals.package_manager.as_ref())
                .map(|s| s.as_str())
                .unwrap_or("npm");
            for script in ["test", "lint", "typecheck"] {
                if scripts.contains(script) {
                    let args: Vec<String> = if pm == "npm" && script == "test" {
                        alloc::vec!["test".to_string()]
                    } else {
                        alloc::vec!["run".to_string(), script.to_string()]
                    };
                    jobs.push(CheckJob {
                        id: scoped_id(&alloc::format!("js-{script}"), &dir_name),
                        program: pm.to_string(),
                        args,
                        cwd: cwd.clone(),
                        reason: alloc::format!("{script} script exists and JS/TS changed"),
                    });
                }
            }
        }
    }

    // Go, per module containing a changed .go file.
    if any_ext(&["go"]) || changed_names.contains("go.mod") {
        let dirs = manifest_dirs(signals, "go.mod");
        let mut groups = group_by_manifest(&files_with_ext(changed, &["go"]), &dirs);
        if groups.is_empty() {
            for p in changed.iter().filter(|p| p.ends_with("go.mod")) {
                let dir = p.rsplit_once('/').map(|(d, _)| d.to_string());
                groups.entry(dir).or_default();
            }
        }
        for cwd in groups.keys() {
            let dir_name = cwd.clone().unwrap_or_default();
            if !dirs.contains(&dir_name) {
                continue;
            }
            push_job(
                &mut jobs,
                job_in(
                    scoped_id("go-test", &dir_name),
                    "go",
                    &["test", "./..."],
                    "Go sources changed".into(),
                    cwd.clone(),
                ),
            );
            push_job(
                &mut jobs,
                job_in(
                    scoped_id("go-vet", &dir_name),
                    "go",
                    &["vet", "./..."],
                    "Go sources changed".into(),
                    cwd.clone(),
                ),
            );
        }
    }

    // Nix: format-check the changed files; flake evaluation only
    // when the flake itself changed (it is the expensive one).
    let nix_files = files_with_ext(changed, &["nix"]);
    if !nix_files.is_empty() {
        let mut args: Vec<String> = alloc::vec!["--check".to_string()];
        args.extend(nix_files.iter().cloned());
        jobs.push(CheckJob {
            id: "nix-fmt".into(),
            program: "nixfmt".into(),
            args,
            cwd: None,
            reason: "Nix files changed".into(),
        });
        if changed_names.contains("flake.nix") {
            push_job(
                &mut jobs,
                job(
                    "nix-flake-check",
                    "nix",
                    &["flake", "check", "--no-build"],
                    "flake.nix changed".into(),
                ),
            );
        }
    }

    // Shell
    let sh_files = files_with_ext(changed, &["sh", "bash"]);
    if !sh_files.is_empty() {
        let mut args: Vec<String> = sh_files;
        args.dedup();
        jobs.push(CheckJob {
            id: "shell-shellcheck".into(),
            program: "shellcheck".into(),
            args,
            cwd: None,
            reason: "Shell scripts changed".into(),
        });
    }

    // C / C++ (and a testify Makefile), via its test target only —
    // there is no honest generic compile command without the build
    // system describing itself.
    let c_like = any_ext(&["c", "h", "cpp", "cc", "cxx", "hpp", "hh"]);
    if (c_like || changed_names.contains("Makefile")) && signals.make_targets.contains("test") {
        push_job(
            &mut jobs,
            job(
                "make-test",
                "make",
                &["test"],
                "C/C++ sources or Makefile changed".into(),
            ),
        );
    }

    jobs
}
