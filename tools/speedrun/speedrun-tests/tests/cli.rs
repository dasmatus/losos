//! Properties of the speedrun binary, driven through its command line
//! in throwaway directories: workspaces and merges, sync, conflicts,
//! checks, the artifact cache and git interop. Every case spawns real
//! processes, so the run counts are small.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::OnceLock;

use tear_pbt::prelude::*;

/// Every case spawns processes; on a slow runner the default 30 s
/// for a property's whole search is too little.
const BUDGET_MS: u64 = 10 * 60 * 1000;

/// The binary under test: `SPEEDRUN_BIN`, else a debug build of
/// `../speedrun`, made once per test process.
fn bin() -> &'static Path {
    static BIN: OnceLock<PathBuf> = OnceLock::new();
    BIN.get_or_init(|| {
        if let Some(path) = std::env::var_os("SPEEDRUN_BIN") {
            return PathBuf::from(path);
        }
        let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../speedrun");
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let out = Command::new(cargo)
            .args(["build", "--quiet", "--manifest-path"])
            .arg(crate_dir.join("Cargo.toml"))
            .env_remove("CARGO_TARGET_DIR")
            .output()
            .expect("run cargo build for speedrun");
        assert!(
            out.status.success(),
            "building speedrun failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        crate_dir.join("target/debug/speedrun")
    })
}

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> TempDir {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "speedrun-test-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        TempDir(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run_env(dir: &Path, args: &[&str], envs: &[(&str, &str)]) -> Output {
    let mut cmd = Command::new(bin());
    cmd.current_dir(dir)
        .env("SPEEDRUN_TIME", "1700000000")
        .env_remove("RUST_LOG");
    for (k, v) in envs {
        cmd.env(k, v);
    }
    cmd.args(args).output().unwrap()
}

fn run(dir: &Path, args: &[&str]) -> Output {
    run_env(dir, args, &[])
}

fn ok(dir: &Path, args: &[&str]) -> String {
    let out = run(dir, args);
    assert!(
        out.status.success(),
        "speedrun {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn write(path: &Path, text: impl AsRef<[u8]>) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, text).unwrap();
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

fn s(path: &Path) -> &str {
    path.to_str().unwrap()
}

fn noise(n: usize, seed: u64) -> Vec<u8> {
    let mut state = seed;
    (0..n)
        .map(|_| {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            (state >> 33) as u8
        })
        .collect()
}

fn count_objects(stdout: &str) -> usize {
    // "pushed main 17 object(s), ..."
    stdout
        .split_whitespace()
        .find_map(|tok| tok.parse().ok())
        .unwrap_or_else(|| panic!("no object count in: {stdout}"))
}

fn lines(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("l{i}")).collect()
}

fn text(lines: &[String]) -> String {
    lines.iter().map(|l| format!("{l}\n")).collect()
}

fn git(args: &[&str], dir: &Path) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "Tester")
        .env("GIT_AUTHOR_EMAIL", "t@example.com")
        .env("GIT_COMMITTER_NAME", "Tester")
        .env("GIT_COMMITTER_EMAIL", "t@example.com")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn git_repo(dir: &Path) {
    fs::create_dir_all(dir).unwrap();
    git(&["init", "-q", "--initial-branch=main"], dir);
    git(&["config", "user.email", "t@example.com"], dir);
    git(&["config", "user.name", "Tester"], dir);
}

// ── workspaces and merges ─────────────────────────────────────────

#[tear_pbt::test(runs = 12)]
fn disjoint_edits_in_two_workspaces_merge() {
    property(
        (
            gens::usize_range(3..=8),
            gens::usize_range(0..=7),
            gens::usize_range(0..=7),
        ),
        |_cx, (n, i, j)| {
            assume!(i < n && j < n && i != j);
            let dir = TempDir::new("workspace");
            let base = lines(n);
            ok(&dir.0, &["init"]);
            write(&dir.0.join("f.txt"), text(&base));
            assert!(ok(&dir.0, &["status"]).contains("auto-snapshot"));

            // A linked workspace starts at the same snapshot; its edits
            // auto-commit there and nowhere else.
            let ws = PathBuf::from(ok(&dir.0, &["workspace", "new", "feature"]).trim());
            let mut feature = base.clone();
            feature[i] = "FEATURE".into();
            write(&ws.join("f.txt"), text(&feature));
            assert!(ok(&ws, &["status"]).contains("auto-snapshot"));
            prop_assert_eq!(read(&dir.0.join("f.txt")), text(&base));

            let mut main = base.clone();
            main[j] = "MAIN".into();
            write(&dir.0.join("f.txt"), text(&main));
            ok(&dir.0, &["status"]);
            prop_assert!(ok(&dir.0, &["merge", "feature"]).contains("merged"));
            let mut both = base.clone();
            both[i] = "FEATURE".into();
            both[j] = "MAIN".into();
            prop_assert_eq!(read(&dir.0.join("f.txt")), text(&both));
        },
    )
    .example((5, 0, 4))
    .total_generation_timeout_ms(Some(BUDGET_MS))
    .check();
}

#[tear_pbt::test(runs = 10)]
fn a_conflict_waits_for_its_markers_and_abort_undoes_it() {
    property(
        (gens::usize_range(3..=8), gens::usize_range(0..=7)),
        |_cx, (n, at)| {
            assume!(at < n);
            let dir = TempDir::new("abort");
            let base = lines(n);
            ok(&dir.0, &["init"]);
            write(&dir.0.join("f.txt"), text(&base));
            ok(&dir.0, &["status"]);
            ok(&dir.0, &["workspace", "new", "feat"]);
            let feat = dir.0.join(".workspaces/feat");
            let mut theirs = base.clone();
            theirs[at] = "FEAT".into();
            write(&feat.join("f.txt"), text(&theirs));
            write(&feat.join("new.txt"), "only in feat\n");
            ok(&feat, &["status"]);
            let mut ours = base.clone();
            ours[at] = "MAIN".into();
            write(&dir.0.join("f.txt"), text(&ours));
            ok(&dir.0, &["status"]);

            prop_assert!(!run(&dir.0, &["merge", "feat"]).status.success());
            let marked = read(&dir.0.join("f.txt"));
            prop_assert!(
                marked.contains(
                    "<<<<<<< workspace 'main'\nMAIN\n=======\nFEAT\n>>>>>>> workspace 'feat'\n"
                ),
                "{marked}"
            );
            prop_assert!(
                dir.0.join("new.txt").exists(),
                "the merged part is checked out"
            );
            prop_assert!(ok(&dir.0, &["status"]).contains("conflict markers left in"));
            // A second merge waits for this one.
            prop_assert!(!run(&dir.0, &["merge", "feat"]).status.success());

            ok(&dir.0, &["merge", "--abort"]);
            prop_assert_eq!(read(&dir.0.join("f.txt")), text(&ours));
            prop_assert!(
                !dir.0.join("new.txt").exists(),
                "abort removes what the merge added"
            );
            prop_assert!(!run(&dir.0, &["merge", "--abort"]).status.success());
        },
    )
    .total_generation_timeout_ms(Some(BUDGET_MS))
    .check();
}

// ── snapshots ─────────────────────────────────────────────────────

/// Paths that take turns being a file and a directory.
const SHAPES: [&str; 6] = ["a", "a/b", "a/c/d", "a-b", "x/y", "x"];

/// Make `rel` a file under `root`, clearing a file or directory that
/// stands in its way.
fn put_file(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    let mut at = root.to_path_buf();
    for part in Path::new(rel).parent().into_iter().flat_map(|p| p.iter()) {
        at = at.join(part);
        if at.is_file() {
            fs::remove_file(&at).unwrap();
        }
    }
    if path.is_dir() {
        fs::remove_dir_all(&path).unwrap();
    }
    write(&path, body);
}

fn copy_worktree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap().flatten() {
        if entry.file_name() == ".speedrun" {
            continue;
        }
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_worktree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).unwrap();
        }
    }
}

/// The tree a workspace's head records, read back through git.
fn recorded_tree(work: &Path, bare: &Path) -> String {
    ok(work, &["export-git", s(bare)]);
    git(&["rev-parse", "refs/heads/main^{tree}"], bare)
}

#[tear_pbt::test(runs = 12)]
fn every_snapshot_records_what_a_fresh_scan_records() {
    // Edits right after the last scan, of the same size, with paths
    // swapping between file and directory and exec bits flipping: the
    // stat cache, its recorded tree and the file-level tree update
    // must give the tree a repository that never saw the history gives.
    let step = gens::tuple((
        gens::usize_range(0..=SHAPES.len() - 1),
        gens::u8_range(0..=3),
    ));
    property(gens::vec(step, 1..=6), |_cx, steps| {
        let dir = TempDir::new("fresh");
        let w = dir.0.join("w");
        fs::create_dir_all(&w).unwrap();
        ok(&w, &["init"]);
        for (i, (shape, what)) in steps.iter().enumerate() {
            let rel = SHAPES[*shape];
            let path = w.join(rel);
            match what {
                0 if path.is_dir() => fs::remove_dir_all(&path).unwrap(),
                0 if path.is_file() => fs::remove_file(&path).unwrap(),
                0 => {}
                1 => put_file(&w, rel, &format!("A{i:03}\n")),
                2 => put_file(&w, rel, &format!("B{i:03}\n")),
                _ if path.is_file() => {
                    let mode = fs::metadata(&path).unwrap().permissions().mode();
                    fs::set_permissions(&path, fs::Permissions::from_mode(mode ^ 0o111)).unwrap();
                }
                _ => put_file(&w, rel, &format!("A{i:03}\n")),
            }
            ok(&w, &["status"]);
            let fresh = dir.0.join(format!("fresh{i}"));
            copy_worktree(&w, &fresh);
            ok(&fresh, &["init"]);
            if ok(&fresh, &["snapshot"]).contains("nothing to snapshot") {
                continue;
            }
            prop_assert_eq!(
                recorded_tree(&w, &dir.0.join(format!("w{i}.git"))),
                recorded_tree(&fresh, &dir.0.join(format!("f{i}.git"))),
                "after step {i}"
            );
        }
    })
    .total_generation_timeout_ms(Some(BUDGET_MS))
    .check();
}

#[tear_pbt::test(runs = 8)]
fn log_prints_the_same_whatever_its_read_ahead_hint_says() {
    // `log-hint` only says which files to read early: missing, stale,
    // from another branch of history or garbage, the output is the walk's.
    let hint = gens::u8_range(0..=3);
    property(
        (gens::usize_range(1..=5), gens::usize_range(1..=5), hint),
        |_cx, (first, more, kind)| {
            let dir = TempDir::new("loghint");
            let w = dir.0.join("w");
            fs::create_dir_all(&w).unwrap();
            ok(&w, &["init"]);
            for i in 0..first {
                put_file(&w, "f", &format!("one {i}\n"));
                ok(&w, &["snapshot"]);
            }
            ok(&w, &["log"]);
            let path = w.join(".speedrun/workspaces/main/log-hint");
            let stale = fs::read(&path).unwrap();
            for i in 0..more {
                put_file(&w, "f", &format!("two {i}\n"));
                ok(&w, &["snapshot"]);
            }
            let _ = fs::remove_file(&path);
            let want = ok(&w, &["log"]);
            match kind {
                0 => {
                    let _ = fs::remove_file(&path);
                }
                1 => fs::write(&path, &stale).unwrap(),
                2 => fs::write(&path, "not an id\n\u{0}\u{1}garbage").unwrap(),
                _ => fs::write(&path, format!("{}\n", "ab".repeat(32))).unwrap(),
            }
            prop_assert_eq!(ok(&w, &["log"]), want.clone());
            prop_assert!(ok(&w, &["log", "--limit", "2"]).lines().count() <= 4);
            prop_assert_eq!(ok(&w, &["log"]), want);
        },
    )
    .total_generation_timeout_ms(Some(BUDGET_MS))
    .check();
}

// ── sync ──────────────────────────────────────────────────────────

#[tear_pbt::test(runs = 6)]
fn a_one_line_edit_syncs_as_a_handful_of_objects() {
    property(
        (
            gens::u64_range(0..=u64::MAX),
            gens::usize_range(0..=256 * 1024),
        ),
        |_cx, (seed, at)| {
            let dir = TempDir::new("sync");
            let a = dir.0.join("a");
            fs::create_dir_all(&a).unwrap();
            ok(&a, &["init"]);
            let big = noise(256 * 1024, seed);
            fs::write(a.join("big.bin"), &big).unwrap();
            ok(&a, &["status"]);
            let bare = dir.0.join("bare");
            let first = count_objects(&ok(&a, &["sync", "push", s(&bare)]));
            // 256 KiB of noise is dozens of chunks; how many depends on the bytes.
            prop_assert!(first > 24, "the first push carries the file: {first}");

            let mut edited = big[..at].to_vec();
            edited.extend_from_slice(b"inserted line\n");
            edited.extend_from_slice(&big[at..]);
            fs::write(a.join("big.bin"), &edited).unwrap();
            ok(&a, &["status"]);
            let second = count_objects(&ok(&a, &["sync", "push", s(&bare)]));
            prop_assert!(second <= 12, "one-line edit synced {second} objects");

            // A clone edits and pushes; the original pulls it.
            let b = dir.0.join("b");
            ok(&a, &["clone", s(&bare), s(&b)]);
            prop_assert_eq!(fs::read(b.join("big.bin")).unwrap(), edited.clone());
            let mut tail = edited.clone();
            tail.extend_from_slice(b"tail line\n");
            fs::write(b.join("big.bin"), &tail).unwrap();
            ok(&b, &["status"]);
            ok(&b, &["sync", "push", s(&bare)]);
            ok(&a, &["sync", "pull", s(&bare)]);
            prop_assert_eq!(fs::read(a.join("big.bin")).unwrap(), tail);
        },
    )
    .total_generation_timeout_ms(Some(BUDGET_MS))
    .check();
}

/// Every file under `root` but `.speedrun`, with its bytes and
/// whether it is executable.
fn listing(root: &Path) -> Vec<(String, Vec<u8>, bool)> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>, bool)>) {
        for entry in fs::read_dir(dir).unwrap().flatten() {
            if entry.file_name() == ".speedrun" {
                continue;
            }
            let path = entry.path();
            if entry.file_type().unwrap().is_dir() {
                walk(root, &path, out);
            } else {
                let rel = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                let exec = fs::metadata(&path).unwrap().permissions().mode() & 0o100 != 0;
                out.push((rel, fs::read(&path).unwrap(), exec));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

#[tear_pbt::test(runs = 10)]
fn a_fast_forward_pull_leaves_the_pushed_worktree() {
    // The pushing side deletes, writes and flips exec bits, with paths
    // swapping between file and directory; the pulling side, which
    // never edits, must end with the same files and nothing to record.
    let step = gens::tuple((
        gens::usize_range(0..=SHAPES.len() - 1),
        gens::u8_range(0..=3),
    ));
    property(gens::vec(step, 1..=6), |_cx, steps| {
        let dir = TempDir::new("ffpull");
        let a = dir.0.join("a");
        fs::create_dir_all(&a).unwrap();
        ok(&a, &["init"]);
        put_file(&a, "keep", "kept\n");
        ok(&a, &["status"]);
        let bare = dir.0.join("bare");
        ok(&a, &["sync", "push", s(&bare)]);
        let b = dir.0.join("b");
        ok(&a, &["clone", s(&bare), s(&b)]);
        for (i, (shape, what)) in steps.iter().enumerate() {
            let rel = SHAPES[*shape];
            let path = a.join(rel);
            match what {
                0 if path.is_dir() => fs::remove_dir_all(&path).unwrap(),
                0 if path.is_file() => fs::remove_file(&path).unwrap(),
                0 => {}
                1 => put_file(&a, rel, &format!("A{i:03}\n")),
                2 => put_file(&a, rel, &format!("B{i:03}\n")),
                _ if path.is_file() => {
                    let mode = fs::metadata(&path).unwrap().permissions().mode();
                    fs::set_permissions(&path, fs::Permissions::from_mode(mode ^ 0o111)).unwrap();
                }
                _ => put_file(&a, rel, &format!("A{i:03}\n")),
            }
            ok(&a, &["status"]);
            ok(&a, &["sync", "push", s(&bare)]);
            ok(&b, &["sync", "pull", s(&bare)]);
            prop_assert_eq!(listing(&b), listing(&a), "after step {i}");
            prop_assert!(
                !ok(&b, &["snapshot"]).contains("auto-snapshot"),
                "the pull left edits to record after step {i}"
            );
        }
    })
    .total_generation_timeout_ms(Some(BUDGET_MS))
    .check();
}

#[tear_pbt::test(runs = 8)]
fn a_pull_conflict_resolves_into_a_merge_both_sides_can_pull() {
    let side = gens::alphanumeric().min_len(1).max_len(8);
    property((side.clone(), side), |_cx, (from_a, from_b)| {
        assume!(from_a != from_b && from_a != "base" && from_b != "base");
        let dir = TempDir::new("conflict");
        let a = dir.0.join("a");
        fs::create_dir_all(&a).unwrap();
        ok(&a, &["init"]);
        write(&a.join("f.txt"), "base\n");
        ok(&a, &["status"]);
        let bare = dir.0.join("bare");
        ok(&a, &["sync", "push", s(&bare)]);
        let b = dir.0.join("b");
        ok(&a, &["clone", s(&bare), s(&b)]);

        write(&a.join("f.txt"), format!("{from_a}\n"));
        ok(&a, &["status"]);
        ok(&a, &["sync", "push", s(&bare)]);
        write(&b.join("f.txt"), format!("{from_b}\n"));
        ok(&b, &["status"]);
        let out = run(&b, &["sync", "pull", s(&bare)]);
        prop_assert!(!out.status.success(), "a conflicting pull fails");
        prop_assert!(String::from_utf8_lossy(&out.stderr).contains("f.txt"));
        prop_assert_eq!(
            read(&b.join("f.txt")),
            format!("<<<<<<< workspace 'main'\n{from_b}\n=======\n{from_a}\n>>>>>>> the remote\n")
        );

        // Resolving and running anything records the merge with both
        // parents, so the push fast-forwards over a's snapshot.
        write(&b.join("f.txt"), "from both\n");
        ok(&b, &["status"]);
        prop_assert!(ok(&b, &["log"]).contains("parents:"));
        ok(&b, &["sync", "push", s(&bare)]);
        ok(&a, &["sync", "pull", s(&bare)]);
        prop_assert_eq!(read(&a.join("f.txt")), "from both\n");
    })
    .total_generation_timeout_ms(Some(BUDGET_MS))
    .check();
}

#[tear_pbt::test(runs = 4)]
fn output_into_a_closed_pipe_is_not_a_panic() {
    // `diff` prints every added line: far past the pipe's buffer.
    property(gens::usize_range(5_000..=20_000), |_cx, n| {
        let dir = TempDir::new("pipe");
        ok(&dir.0, &["init"]);
        let body: String = (0..n).map(|i| format!("line {i:08}\n")).collect();
        write(&dir.0.join("f.txt"), body);
        ok(&dir.0, &["snapshot"]);
        let mut child = Command::new(bin())
            .current_dir(&dir.0)
            .arg("diff")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        drop(child.stdout.take());
        let out = child.wait_with_output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        prop_assert!(!stderr.contains("panicked"), "{stderr}");
        prop_assert!(out.status.success(), "{stderr}");
    })
    .total_generation_timeout_ms(Some(BUDGET_MS))
    .check();
}

// ── checks and caches ─────────────────────────────────────────────

fn fake_tool(dir: &Path, name: &str, script: &str) -> String {
    let fakebin = dir.join("fakebin");
    fs::create_dir_all(&fakebin).unwrap();
    let tool = fakebin.join(name);
    fs::write(&tool, script).unwrap();
    fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
    format!(
        "{}:{}",
        fakebin.display(),
        std::env::var("PATH").unwrap_or_default()
    )
}

#[tear_pbt::test(runs = 6)]
fn check_runs_only_the_relevant_suites_and_replays_green_ones() {
    property(
        (gens::alphanumeric().min_len(1).max_len(8), gens::bool()),
        |cx, (module, with_notes)| {
            let dir = TempDir::new("check");
            ok(&dir.0, &["init"]);
            let path = fake_tool(&dir.0, "ruff", "#!/bin/sh\necho fake-ruff-ok\n");
            write(&dir.0.join("pyproject.toml"), "[tool.ruff]\n");
            write(&dir.0.join(format!("{module}.py")), "x = 1\n");
            if with_notes {
                cx.collect("with a Markdown change");
                write(&dir.0.join("notes.md"), "# notes\n");
            }
            let first = run_env(&dir.0, &["check"], &[("PATH", &path)]);
            prop_assert!(
                first.status.success(),
                "{}",
                String::from_utf8_lossy(&first.stderr)
            );
            let out = String::from_utf8_lossy(&first.stdout).into_owned();
            prop_assert!(out.contains("python-ruff"), "{out}");
            prop_assert!(
                !out.contains("rust-test"),
                "a Python change runs no Rust: {out}"
            );

            let second = run_env(&dir.0, &["check"], &[("PATH", &path)]);
            let out = String::from_utf8_lossy(&second.stdout).into_owned();
            prop_assert!(
                out.contains("cached"),
                "the second run hits the cache: {out}"
            );
            prop_assert!(out.contains("fake-ruff-ok"), "cached output replays: {out}");
        },
    )
    .total_generation_timeout_ms(Some(BUDGET_MS))
    .check();
}

#[tear_pbt::test(runs = 3)]
fn cargo_jobs_share_a_target_dir_in_the_cache() {
    property(gens::alphanumeric().min_len(1).max_len(8), |_cx, name| {
        let dir = TempDir::new("cargoenv");
        ok(&dir.0, &["init"]);
        let path = fake_tool(
            &dir.0,
            "cargo",
            "#!/bin/sh\nif [ \"$1\" = test ]; then printf %s \"$CARGO_TARGET_DIR\" > cargo-target-env.txt; fi\necho fake-cargo-ok\n",
        );
        write(
            &dir.0.join("Cargo.toml"),
            format!("[package]\nname=\"x{name}\"\nversion=\"0.1.0\"\nedition=\"2021\"\n"),
        );
        write(&dir.0.join("lib.rs"), "pub fn x() {}\n");
        let out = run_env(&dir.0, &["check"], &[("PATH", &path)]);
        prop_assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let recorded = read(&dir.0.join("cargo-target-env.txt"));
        prop_assert!(recorded.contains(".speedrun/cache/cargo"), "{recorded:?}");
        prop_assert!(Path::new(&recorded).is_dir(), "target dir created: {recorded}");
    })
    .total_generation_timeout_ms(Some(BUDGET_MS))
    .check();
}

#[tear_pbt::test(runs = 8)]
fn cached_artifacts_come_back_for_their_key_only() {
    let content = gens::alphanumeric().min_len(1).max_len(16);
    property(
        (content.clone(), content.clone(), content),
        |_cx, (lock1, lock2, code)| {
            assume!(lock1 != lock2);
            let dir = TempDir::new("artifacts");
            ok(&dir.0, &["init"]);
            write(&dir.0.join("bun.lock"), &lock1);
            write(&dir.0.join("node_modules/pkg/index.js"), &code);
            let key = ok(&dir.0, &["cache", "key", "bun.lock"]).trim().to_string();
            ok(
                &dir.0,
                &["cache", "put", "nm", "--key", &key, "node_modules"],
            );
            fs::remove_dir_all(dir.0.join("node_modules")).unwrap();
            ok(&dir.0, &["cache", "get", "nm", "--key", &key, "."]);
            prop_assert_eq!(read(&dir.0.join("node_modules/pkg/index.js")), code);
            prop_assert!(ok(&dir.0, &["cache", "list"]).contains("nm"));

            // Another lockfile is another key: a miss, not stale data.
            write(&dir.0.join("bun.lock"), &lock2);
            let key2 = ok(&dir.0, &["cache", "key", "bun.lock"]).trim().to_string();
            prop_assert_ne!(&key2, &key);
            let out = run(&dir.0, &["cache", "get", "nm", "--key", &key2, "."]);
            prop_assert!(!out.status.success(), "a changed lockfile must miss");
        },
    )
    .total_generation_timeout_ms(Some(BUDGET_MS))
    .check();
}

// ── git interop ───────────────────────────────────────────────────

#[tear_pbt::test(runs = 6)]
fn git_history_survives_import_and_export() {
    let branch = gens::constant_from([
        "feature/x".to_string(),
        "fix-1".to_string(),
        "a/b/c".to_string(),
    ]);
    let body = gens::alphanumeric().min_len(1).max_len(12);
    property(
        (branch, body.clone(), body),
        |_cx, (branch, first, edit)| {
            assume!(first != edit);
            let dir = TempDir::new("git");
            let src = dir.0.join("src");
            git_repo(&src);
            write(&src.join("dir/f.txt"), format!("{first}\n"));
            git(&["add", "-A"], &src);
            git(&["commit", "-qm", "initial"], &src);
            git(&["checkout", "-qb", &branch], &src);
            write(&src.join("feat.txt"), "feature\n");
            git(&["add", "-A"], &src);
            git(&["commit", "-qm", "feature work"], &src);
            git(&["checkout", "-q", "main"], &src);

            let work = dir.0.join("work");
            fs::create_dir_all(&work).unwrap();
            ok(&work, &["init"]);
            ok(&work, &["import-git", s(&src)]);
            prop_assert_eq!(read(&work.join("dir/f.txt")), format!("{first}\n"));
            let ws = ok(&work, &["workspace", "list"]);
            prop_assert!(ws.lines().count() >= 2, "a workspace per branch: {ws}");

            write(&work.join("dir/f.txt"), format!("{edit}\n"));
            ok(&work, &["status"]);
            let bare = dir.0.join("exported.git");
            ok(&work, &["export-git", s(&bare)]);
            let branches = git(&["branch", "--format=%(refname:short)"], &bare);
            prop_assert!(branches.lines().any(|b| b == branch), "{branches}");
            prop_assert_eq!(git(&["show", "main:dir/f.txt"], &bare), format!("{edit}\n"));
            prop_assert_eq!(
                git(&["show", &format!("{branch}:feat.txt")], &bare),
                "feature\n"
            );

            // A fresh export's HEAD names main, so a plain clone checks out.
            let clone = dir.0.join("cloned");
            git(&["clone", "-q", s(&bare), s(&clone)], &dir.0);
            prop_assert_eq!(read(&clone.join("dir/f.txt")), format!("{edit}\n"));
        },
    )
    .total_generation_timeout_ms(Some(BUDGET_MS))
    .check();
}

#[tear_pbt::test(runs = 3)]
fn gitlinks_keep_their_submodule_sha() {
    property(gens::alphanumeric().min_len(1).max_len(12), |_cx, code| {
        let dir = TempDir::new("gitlink");
        let sub_src = dir.0.join("sub-src");
        git_repo(&sub_src);
        write(&sub_src.join("code.txt"), format!("{code}\n"));
        git(&["add", "-A"], &sub_src);
        git(&["commit", "-qm", "sub initial"], &sub_src);
        let sub_head = git(&["rev-parse", "HEAD"], &sub_src).trim().to_string();

        let src = dir.0.join("src");
        git_repo(&src);
        write(&src.join("top.txt"), "top\n");
        git(&["add", "-A"], &src);
        git(&["commit", "-qm", "initial"], &src);
        git(
            &[
                "-c",
                "protocol.file.allow=always",
                "submodule",
                "add",
                "-q",
                s(&sub_src),
                "sub",
            ],
            &src,
        );
        git(&["commit", "-qm", "add submodule"], &src);

        let work = dir.0.join("work");
        fs::create_dir_all(&work).unwrap();
        ok(&work, &["init"]);
        ok(&work, &["import-git", s(&src)]);
        prop_assert!(work.join(".gitmodules").exists());
        prop_assert!(
            work.join("sub").is_dir(),
            "a gitlink checks out as a directory"
        );

        let bare = dir.0.join("exported.git");
        ok(&work, &["export-git", s(&bare)]);
        let listing = git(&["ls-tree", "main"], &bare);
        prop_assert!(
            listing.contains(&format!("160000 commit {sub_head}\tsub")),
            "{listing}"
        );
    })
    .total_generation_timeout_ms(Some(BUDGET_MS))
    .check();
}

#[tear_pbt::test(runs = 4)]
fn tracked_but_ignored_files_survive_import_and_edits() {
    let name = gens::alphanumeric().min_len(1).max_len(8);
    property((name.clone(), name), |_cx, (file, folder)| {
        assume!(file != folder);
        let tracked = format!("{file}.txt");
        let dir = TempDir::new("tracked-ignored");
        let src = dir.0.join("src");
        git_repo(&src);
        write(&src.join(".gitignore"), format!("{tracked}\n{folder}/\n"));
        write(&src.join(&tracked), "force-added\n");
        write(
            &src.join(format!("{folder}/kept.txt")),
            "also force-added\n",
        );
        write(&src.join("normal.txt"), "normal\n");
        git(&["add", "-f", "."], &src);
        git(&["commit", "-qm", "initial"], &src);

        let work = dir.0.join("work");
        fs::create_dir_all(&work).unwrap();
        ok(&work, &["init"]);
        ok(&work, &["import-git", s(&src)]);
        prop_assert_eq!(read(&work.join(&tracked)), "force-added\n");
        // Status does not snapshot tracked-but-ignored files away.
        let out = ok(&work, &["status"]);
        prop_assert!(out.contains("clean") && !out.contains("deleted"), "{out}");
        // Editing one is a plain modification.
        write(&work.join(&tracked), "edited\n");
        let out = ok(&work, &["status"]);
        prop_assert!(out.contains(&format!("modified {tracked}")), "{out}");
    })
    .total_generation_timeout_ms(Some(BUDGET_MS))
    .check();
}
