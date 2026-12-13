//! `speedrun check`: run only the test suites and linters that the
//! changed files need, in parallel — and cache heavily.
//!
//! The cache is shared by every workspace (`.speedrun/cache/`, not
//! per-workspace state) and keyed by exactly what a result depends
//! on: the job's program, args and working directory, the tool's
//! own `--version`, and the blob ids of the changed files relevant
//! to that job's language in that package. A hit replays the stored
//! output instead of re-running the suite. Cargo test/clippy jobs
//! additionally run against a persistent per-package
//! `CARGO_TARGET_DIR` (compiled dependencies survive across runs
//! and workspaces) with `sccache` as `RUSTC_WRAPPER` when present.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use speedrun_core::check::{detect, CheckJob, RepoSignals};
use speedrun_core::hash::ObjectId;
use speedrun_core::object::Object;
use tracing::info;

use crate::error::{Fail, Result};
use crate::repo::{ensure_snapshot, FsStore, Repo};

#[derive(Clone)]
enum Outcome {
    Passed(String),
    Failed(String),
    Skipped(String),
    Cached,
}

type ToRun = Vec<(
    usize,
    CheckJob,
    String,
    Option<PathBuf>,
    Vec<(String, ObjectId, Option<crate::repo::StatEntry>)>,
)>;

struct JobResult {
    index: usize,
    outcome: Outcome,
    millis: u128,
    key: String,
    expected: Vec<(String, ObjectId, Option<crate::repo::StatEntry>)>,
}

const MANIFESTS: [&str; 6] = [
    "Cargo.toml",
    "package.json",
    "pyproject.toml",
    "go.mod",
    "flake.nix",
    "Makefile",
];

fn gather_signals(repo: &Repo, files: &speedrun_core::tree::FileMap) -> RepoSignals {
    let mut signals = RepoSignals::default();
    for path in files.keys() {
        let base = path.rsplit('/').next().unwrap_or(path);
        if MANIFESTS.contains(&base) {
            signals.manifests.insert(path.clone());
        }
        if path.split('/').any(|c| c == "tests" || c == "test") || base.starts_with("test_") {
            signals.has_tests = true;
        }
    }

    if let Ok(text) = fs::read_to_string(repo.root.join("package.json")) {
        for script in ["test", "lint", "typecheck"] {
            if has_json_script(&text, script) {
                signals.scripts.insert(script.to_string());
            }
        }
        signals.package_manager = Some(package_manager(&repo.root).to_string());
    }

    // Per-package JS facts for monorepos: scripts keyed by the
    // directory holding each package.json, package manager by the
    // directory holding each lockfile found in the tree.
    for path in files.keys() {
        let base = path.rsplit('/').next().unwrap_or(path);
        let dir = path
            .rsplit_once('/')
            .map(|(d, _)| d.to_string())
            .unwrap_or_default();
        if base == "package.json" {
            if let Ok(text) = fs::read_to_string(repo.root.join(path)) {
                let set = signals.package_scripts.entry(dir.clone()).or_default();
                for script in ["test", "lint", "typecheck"] {
                    if has_json_script(&text, script) {
                        set.insert(script.to_string());
                    }
                }
            }
        }
        let pm = match base {
            "bun.lockb" | "bun.lock" => Some("bun"),
            "pnpm-lock.yaml" => Some("pnpm"),
            "yarn.lock" => Some("yarn"),
            "package-lock.json" => Some("npm"),
            _ => None,
        };
        if let Some(pm) = pm {
            signals
                .package_managers
                .entry(dir)
                .or_insert_with(|| pm.to_string());
        }
    }

    if let Ok(text) = fs::read_to_string(repo.root.join("pyproject.toml")) {
        for marker in ["pytest", "ruff", "mypy"] {
            if text.contains(marker) {
                signals.scripts.insert(marker.to_string());
            }
        }
    }
    if let Ok(text) = fs::read_to_string(repo.root.join("Makefile")) {
        for line in text.lines() {
            if line.starts_with(|c: char| c.is_whitespace()) || line.starts_with('#') {
                continue;
            }
            if let Some((target, _)) = line.split_once(':') {
                let target = target.trim();
                if !target.is_empty()
                    && target
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
                {
                    signals.make_targets.insert(target.to_string());
                }
            }
        }
    }
    signals
}

fn has_json_script(text: &str, name: &str) -> bool {
    let needle = format!("\"{name}\"");
    let mut from = 0;
    while let Some(pos) = text[from..].find(&needle) {
        let after = &text[from + pos + needle.len()..];
        let after = after.trim_start();
        if after.starts_with(':') {
            return true;
        }
        from += pos + needle.len();
    }
    false
}

fn package_manager(root: &Path) -> &'static str {
    for (file, pm) in [
        ("bun.lockb", "bun"),
        ("bun.lock", "bun"),
        ("pnpm-lock.yaml", "pnpm"),
        ("yarn.lock", "yarn"),
    ] {
        if root.join(file).exists() {
            return pm;
        }
    }
    "npm"
}

/// Test-execution results are never replayed: they can depend on
/// time, randomness and the network. Warm cargo target dirs still
/// make the rerun compile-cheap; lint/fmt/clippy-class jobs (the
/// deterministic ones) are the cacheable kind.
fn cacheable(job: &CheckJob) -> bool {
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
fn relevant_files(
    job: &CheckJob,
    changed: &[String],
    all: &speedrun_core::tree::FileMap,
) -> Vec<String> {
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

/// Verify a relevant file's current blob id (post-run TOCTOU
/// check: the job ran against the live tree, the key was computed
/// from the snapshot — if they diverged during the run, the result
/// must not be stored under the old key). Stat-first: an unchanged
/// stat against the snapshot's entry vouches for the blob without
/// re-reading or re-chunking the file; only stat-changed files are
/// re-hashed (from their bytes, discarding chunk payloads).
fn current_blob(
    repo: &Repo,
    rel: &str,
    expected: &ObjectId,
    stat: Option<&crate::repo::StatEntry>,
) -> Option<ObjectId> {
    let abs = repo.root.join(rel);
    let md = fs::symlink_metadata(&abs).ok()?;
    let link = md.file_type().is_symlink();
    if let Some(st) = stat {
        if let Ok((size, mtime_ns, mode)) = crate::repo::stat_of(&md, link) {
            if size == st.size && mtime_ns == st.mtime_ns && mode == st.mode {
                return Some(*expected);
            }
        }
    }
    let data = if link {
        fs::read_link(&abs)
            .ok()?
            .to_string_lossy()
            .into_owned()
            .into_bytes()
    } else if md.is_file() {
        fs::read(&abs).ok()?
    } else {
        return None;
    };
    let ids: Vec<ObjectId> = speedrun_core::chunk::chunk_bounds(&data)
        .iter()
        .map(|(a, b)| speedrun_core::chunk::chunk_id(&data[*a..*b]))
        .collect();
    Some(Object::Blob(ids).id())
}

/// Run a probe command (`--version` / `rustc -vV`) capped at
/// 64 KiB of output and a 2 s deadline: a hanging or spewing tool
/// must not hang or OOM the whole check before any job runs.
fn probe_output<S: AsRef<std::ffi::OsStr>>(program: &str, args: &[S], cwd: &Path) -> String {
    use std::io::Read as _;
    let mut child = match Command::new(program)
        .args(args)
        .current_dir(cwd)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
    {
        Ok(c) => c,
        Err(_) => return String::new(),
    };
    let mut pipe = child.stdout.take();
    let reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(p) = pipe.take() {
            let _ = p.take(65_536).read_to_end(&mut buf);
        }
        buf
    });
    let deadline = Instant::now() + std::time::Duration::from_secs(2);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            Err(_) => break,
        }
    }
    let bytes = reader.join().unwrap_or_default();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn on_path(program: &str) -> bool {
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path).any(|d| d.join(program).is_file())
}

fn cargo_target_dir(repo: &Repo, job: &CheckJob, rustc_id: &str) -> Option<PathBuf> {
    if job.program != "cargo" {
        return None;
    }
    let mode = match job.args.first().map(|s| s.as_str()) {
        Some(m @ ("test" | "clippy")) => m.to_string(),
        _ => return None,
    };
    let cwd_name = job.cwd.as_deref().unwrap_or("");
    let slug: String = if cwd_name.is_empty() {
        "root".to_string()
    } else {
        cwd_name.replace('/', "-")
    };
    // Namespaced by worktree, package, mode and toolchain: a target
    // dir shared across worktrees anchors cargo's dep-info to the
    // first builder's absolute paths and can run another worktree's
    // stale test binary.
    let material = format!("{}|{}|{}|{}", repo.root.display(), cwd_name, mode, rustc_id);
    let short = &ObjectId::from_bytes(material.as_bytes()).to_hex()[..12];
    let dir = repo
        .common
        .join("cache/cargo")
        .join(format!("{slug}-{mode}-{short}"));
    let _ = fs::create_dir_all(&dir);
    Some(dir)
}

const KEY_ENV: [&str; 13] = [
    "RUSTFLAGS",
    "CARGO_ENCODED_RUSTFLAGS",
    "RUSTDOCFLAGS",
    "CARGO_INCREMENTAL",
    "CC",
    "CXX",
    "CFLAGS",
    "CXXFLAGS",
    "SOURCE_DATE_EPOCH",
    "CARGO_NET_OFFLINE",
    "RUSTC_WRAPPER",
    "RUSTC_WORKSPACE_WRAPPER",
    "CARGO_BUILD_TARGET",
];

fn cache_key(
    job: &CheckJob,
    relevant: &[String],
    files: &speedrun_core::tree::FileMap,
    version: &str,
) -> String {
    fn seg(buf: &mut Vec<u8>, s: &str) {
        buf.extend_from_slice(&(s.len() as u64).to_be_bytes());
        buf.extend_from_slice(s.as_bytes());
    }
    let mut buf: Vec<u8> = Vec::new();
    seg(&mut buf, "speedrun-check-v2");
    seg(&mut buf, &job.program);
    for a in &job.args {
        seg(&mut buf, a);
    }
    seg(&mut buf, job.cwd.as_deref().unwrap_or(""));
    seg(&mut buf, version);
    for name in KEY_ENV {
        if let Ok(v) = std::env::var(name) {
            seg(&mut buf, &format!("{name}={v}"));
        }
    }
    for path in relevant {
        if let Some((_, blob)) = files.get(path) {
            seg(&mut buf, path);
            seg(&mut buf, &blob.to_hex());
        }
    }
    ObjectId::from_bytes(&buf).to_hex()
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

struct CacheEntry {
    job_id: String,
    millis: u128,
}

/// The legacy shared/per-workspace index files, read lazily and
/// only on a per-key miss (the immutable per-key files are the
/// primary store; see cache_hit).
fn load_legacy_cache(repo: &Repo) -> BTreeMap<String, CacheEntry> {
    let mut out: BTreeMap<String, CacheEntry> = BTreeMap::new();
    let legacy = [
        repo.meta_dir(&repo.workspace).join("check-cache"),
        repo.common.join("cache/check-cache"),
    ];
    for path in &legacy {
        if let Ok(text) = fs::read_to_string(path) {
            for line in text.lines() {
                let mut f = line.split('\t');
                if let (Some(k), Some(job)) = (f.next(), f.next()) {
                    out.insert(
                        k.to_string(),
                        CacheEntry {
                            job_id: job.to_string(),
                            millis: f.next().and_then(|s| s.parse().ok()).unwrap_or(0),
                        },
                    );
                }
            }
        }
    }
    out
}

/// Is there a cached green result for `key`? One metadata probe of
/// the per-key file, falling back to the legacy index (loaded once
/// per run on first miss). The old shape read and parsed every
/// cache entry ever written on every check.
fn cache_hit(repo: &Repo, key: &str, legacy: &mut Option<BTreeMap<String, CacheEntry>>) -> bool {
    if repo.common.join("cache/checks").join(key).exists() {
        return true;
    }
    legacy
        .get_or_insert_with(|| load_legacy_cache(repo))
        .contains_key(key)
}

fn write_cache_entry(repo: &Repo, key: &str, entry: &CacheEntry) -> Result<()> {
    let dir = repo.common.join("cache/checks");
    fs::create_dir_all(&dir)?;
    let tmp = dir.join(format!(".tmp-{key}-{}", std::process::id()));
    fs::write(&tmp, format!("{}\t{}\n", entry.job_id, entry.millis))?;
    fs::rename(&tmp, dir.join(key))?;
    Ok(())
}

fn cap_output(text: &str) -> String {
    const MAX: usize = 256 * 1024;
    if text.len() <= MAX {
        return text.to_string();
    }
    let start = text.len() - MAX;
    let mut at = start;
    while at < text.len() && !text.is_char_boundary(at) {
        at += 1;
    }
    format!("…(truncated)\n{}", &text[at..])
}

fn run_one(
    repo: &Repo,
    job: &CheckJob,
    target_dir: Option<&Path>,
    use_sccache: bool,
) -> (Outcome, u128, String) {
    let start = Instant::now();
    let cwd = match &job.cwd {
        Some(d) => repo.root.join(d),
        None => repo.root.clone(),
    };
    let mut cmd = Command::new(&job.program);
    cmd.args(&job.args).current_dir(&cwd);
    if let Some(dir) = target_dir {
        cmd.env("CARGO_TARGET_DIR", dir);
    }
    if use_sccache {
        if std::env::var_os("RUSTC_WRAPPER").is_none() {
            cmd.env("RUSTC_WRAPPER", "sccache");
        }
        // sccache cannot cache incremental artifacts.
        if std::env::var_os("CARGO_INCREMENTAL").is_none() {
            cmd.env("CARGO_INCREMENTAL", "0");
        }
    }
    let combined = |out: &std::process::Output| {
        let mut s = String::from_utf8_lossy(&out.stdout).into_owned();
        if !out.stderr.is_empty() {
            s.push_str(&String::from_utf8_lossy(&out.stderr));
        }
        cap_output(&s)
    };
    match cmd.output() {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (
            Outcome::Skipped(format!("{} not on PATH", job.program)),
            start.elapsed().as_millis(),
            String::new(),
        ),
        Err(e) => (
            Outcome::Failed(format!("could not run: {e}")),
            start.elapsed().as_millis(),
            String::new(),
        ),
        Ok(out) => {
            let ms = start.elapsed().as_millis();
            let text = combined(&out);
            if out.status.success() {
                (Outcome::Passed(text.clone()), ms, text)
            } else {
                let tail = text
                    .chars()
                    .rev()
                    .take(1500)
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect::<String>();
                (
                    Outcome::Failed(format!("exit {}\n{tail}", out.status)),
                    ms,
                    text,
                )
            }
        }
    }
}

pub fn run_check(
    repo: &Repo,
    store: &mut FsStore,
    jobs: usize,
    all: bool,
    force: bool,
) -> Result<()> {
    let snap = ensure_snapshot(repo, store, jobs)?;
    let changed: Vec<String> = if all || snap.head.is_none() {
        snap.files.keys().cloned().collect()
    } else {
        crate::repo::snapshot_changes(store, &snap)?
            .into_iter()
            .map(|c| c.path)
            .collect()
    };

    if changed.is_empty() {
        println!("no relevant checks for 0 changed file(s)");
        return Ok(());
    }
    let signals = gather_signals(repo, &snap.files);
    let planned = detect(&signals, &changed);
    if planned.is_empty() {
        println!("no relevant checks for {} changed file(s)", changed.len());
        return Ok(());
    }
    for j in &planned {
        info!(check = %j.id, program = %j.program, reason = %j.reason, "planned");
    }

    // Tool versions are part of every key: a toolchain upgrade must
    // not replay yesterday's green. Probe only programs that feed a
    // key (cacheable jobs, plus cargo/rustc for target-dir namespacing
    // and cargo keys), in parallel, each time-boxed: sequential
    // unbounded probes cost ~100ms+ on real tools and hang forever
    // on a stuck one. Cargo keys also carry the full `rustc -vV`.
    let mut needed: BTreeSet<String> = planned
        .iter()
        .filter(|j| cacheable(j))
        .map(|j| j.program.clone())
        .collect();
    let any_cargo = planned.iter().any(|j| j.program == "cargo");
    if any_cargo {
        needed.insert("cargo".to_string());
    }
    let mut versions: BTreeMap<String, String> = BTreeMap::new();
    let mut rustc_vv = String::new();
    if !needed.is_empty() || any_cargo {
        let mut tasks: Vec<(String, Vec<String>)> = needed
            .iter()
            .map(|p| (p.clone(), vec!["--version".to_string()]))
            .collect();
        if any_cargo {
            tasks.push(("rustc".to_string(), vec!["-vV".to_string()]));
        }
        let bag: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());
        let bag_ref = &bag;
        std::thread::scope(|s| {
            for (prog, args) in tasks {
                s.spawn(move || {
                    let out = probe_output(&prog, &args, &repo.root);
                    let val = if prog == "rustc" {
                        out
                    } else {
                        out.lines().next().unwrap_or("").trim().to_string()
                    };
                    if let Ok(mut b) = bag_ref.lock() {
                        b.insert(prog, val);
                    }
                });
            }
        });
        versions = bag.into_inner().unwrap_or_else(|e| e.into_inner());
        rustc_vv = versions.remove("rustc").unwrap_or_default();
    }
    let rustc_id = if any_cargo {
        format!(
            "{}|{}",
            versions.get("cargo").map(|s| s.as_str()).unwrap_or(""),
            rustc_vv
        )
    } else {
        String::new()
    };
    if any_cargo {
        versions.insert("cargo".to_string(), rustc_id.clone());
    }
    let use_sccache = on_path("sccache");

    let mut legacy_cache: Option<BTreeMap<String, CacheEntry>> = None;
    let outputs_dir = repo.common.join("cache/check-outputs");

    let mut results: Vec<JobResult> = Vec::new();
    let mut to_run: ToRun = Vec::new();
    for (i, job) in planned.iter().enumerate() {
        let relevant = relevant_files(job, &changed, &snap.files);
        let expected: Vec<(String, ObjectId, Option<crate::repo::StatEntry>)> = relevant
            .iter()
            .filter_map(|path| {
                snap.files
                    .get(path)
                    .map(|(_, id)| (path.clone(), *id, snap.stats.get(path).cloned()))
            })
            .collect();
        let key = cache_key(
            job,
            &relevant,
            &snap.files,
            versions.get(&job.program).map(|s| s.as_str()).unwrap_or(""),
        );
        if cacheable(job) && !force && cache_hit(repo, &key, &mut legacy_cache) {
            results.push(JobResult {
                index: i,
                outcome: Outcome::Cached,
                millis: 0,
                key,
                expected: Vec::new(),
            });
        } else {
            let target = cargo_target_dir(repo, job, &rustc_id);
            to_run.push((i, job.clone(), key, target, expected));
        }
    }

    if !to_run.is_empty() {
        let next = AtomicUsize::new(0);
        let bag: Mutex<Vec<JobResult>> = Mutex::new(Vec::new());
        let workers = jobs.max(1).min(to_run.len());
        std::thread::scope(|s| {
            for _ in 0..workers {
                s.spawn(|| loop {
                    let n = next.fetch_add(1, Ordering::SeqCst);
                    if n >= to_run.len() {
                        break;
                    }
                    let (i, job, key, target, expected) = &to_run[n];
                    let (outcome, millis, _text) =
                        run_one(repo, job, target.as_deref(), use_sccache);
                    bag.lock()
                        .map(|mut b| {
                            b.push(JobResult {
                                index: *i,
                                outcome,
                                millis,
                                key: key.clone(),
                                expected: expected.clone(),
                            })
                        })
                        .ok();
                });
            }
        });
        results.extend(bag.into_inner().unwrap_or_else(|e| e.into_inner()));

        // Persist from the main thread only, and only results whose
        // inputs are still exactly what the key was computed from
        // (verify-after-run closes the snapshot/live-tree TOCTOU).
        let mut verified: std::collections::HashMap<(String, ObjectId, i128), bool> =
            std::collections::HashMap::new();
        for r in &results {
            let Outcome::Passed(text) = &r.outcome else {
                continue;
            };
            let job = &planned[r.index];
            if !cacheable(job) {
                continue;
            }
            let unchanged = r.expected.iter().all(|(path, id, st)| {
                let sig = (
                    path.clone(),
                    *id,
                    st.as_ref().map(|s| s.mtime_ns).unwrap_or(0),
                );
                *verified.entry(sig).or_insert_with(|| {
                    current_blob(repo, path, id, st.as_ref()).as_ref() == Some(id)
                })
            });
            if !unchanged {
                tracing::warn!(check = %job.id, "inputs changed during the run; not caching");
                continue;
            }
            let entry = CacheEntry {
                job_id: job.id.clone(),
                millis: now_ms(),
            };
            if let Err(e) = write_cache_entry(repo, &r.key, &entry) {
                tracing::warn!(check = %job.id, "could not write cache entry: {e}");
                continue;
            }
            if !text.trim().is_empty() && fs::create_dir_all(&outputs_dir).is_ok() {
                let tmp = outputs_dir.join(format!(".tmp{}-{}", std::process::id(), r.key));
                if fs::write(&tmp, text).is_ok() {
                    let _ = fs::rename(&tmp, outputs_dir.join(format!("{}.log", r.key)));
                }
            }
        }
    }

    results.sort_by_key(|r| r.index);
    let mut failed: Vec<String> = Vec::new();
    for r in &results {
        let job = &planned[r.index];
        match &r.outcome {
            Outcome::Passed(_) => println!("✓ {} ({} ms)", job.id, r.millis),
            Outcome::Cached => {
                println!("↷ {} (cached)", job.id);
                if let Ok(text) = fs::read_to_string(outputs_dir.join(format!("{}.log", r.key))) {
                    let text = text.trim_end();
                    if !text.is_empty() {
                        println!("{text}");
                    }
                }
            }
            Outcome::Skipped(why) => {
                println!("- {} skipped: {why}", job.id);
                tracing::warn!(check = %job.id, "{why}");
            }
            Outcome::Failed(detail) => {
                println!("✗ {} ({} ms)", job.id, r.millis);
                failed.push(format!("{}:\n{detail}", job.id));
            }
        }
    }
    if failed.is_empty() {
        Ok(())
    } else {
        Err(Fail::new(
            "speedrun::check-failed",
            format!("{} check(s) failed", failed.len()),
        )
        .help(failed.join("\n\n")))
    }
}
