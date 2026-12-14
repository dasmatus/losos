use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_speedrun")
}

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> TempDir {
        let n = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let path =
            std::env::temp_dir().join(format!("speedrun-test-{tag}-{}-{n}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        TempDir(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run(dir: &Path, args: &[&str]) -> Output {
    run_env(dir, args, &[])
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

fn ok(dir: &Path, args: &[&str]) -> String {
    let out = run(dir, args);
    assert!(
        out.status.success(),
        "speedrun {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn write(path: &Path, text: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, text).unwrap();
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

fn count_objects(stdout: &str) -> usize {
    // "pushed main 17 object(s), ..."
    for tok in stdout.split_whitespace() {
        if let Ok(n) = tok.parse::<usize>() {
            return n;
        }
    }
    panic!("no object count in: {stdout}");
}

#[test]
fn workspaces_auto_commit_and_merge_without_branch_bookkeeping() {
    let dir = TempDir::new("workspace");
    ok(&dir.0, &["init"]);
    write(&dir.0.join("f.txt"), "l1\nl2\nl3\nl4\nl5\n");
    let out = ok(&dir.0, &["status"]);
    assert!(out.contains("auto-snapshot"), "{out}");

    // A linked workspace starts at the same snapshot; its edits
    // auto-commit there and nowhere else.
    let ws_path = ok(&dir.0, &["workspace", "new", "feature"]);
    let ws = PathBuf::from(ws_path.trim());
    assert!(
        ws.join("f.txt").exists(),
        "ws={} root={:?} entries={:?}",
        ws.display(),
        dir.0,
        fs::read_dir(dir.0.join(".workspaces/feature"))
            .map(|rd| rd.flatten().map(|e| e.file_name()).collect::<Vec<_>>())
            .unwrap_or_default()
    );
    write(&ws.join("f.txt"), "L1 featured\nl2\nl3\nl4\nl5\n");
    let out = ok(&ws, &["status"]);
    assert!(out.contains("auto-snapshot"), "{out}");
    assert!(
        read(&dir.0.join("f.txt")).starts_with("l1\n"),
        "main untouched"
    );

    // Disjoint edits merge: this is the everyday case that used to
    // be a manual merge with conflict bookkeeping.
    write(&dir.0.join("f.txt"), "l1\nl2\nl3\nl4\nL5 main\n");
    ok(&dir.0, &["status"]);
    let out = ok(&dir.0, &["merge", "feature"]);
    assert!(out.contains("merged"), "{out}");
    assert_eq!(
        read(&dir.0.join("f.txt")),
        "L1 featured\nl2\nl3\nl4\nL5 main\n"
    );
}

#[test]
fn sync_sends_only_missing_chunks_and_pull_merges() {
    let dir = TempDir::new("sync");
    let a = dir.0.join("a");
    fs::create_dir_all(&a).unwrap();
    ok(&a, &["init"]);

    // 256 KiB of deterministic noise.
    let mut state = 42u64;
    let mut big: Vec<u8> = (0..256 * 1024)
        .map(|_| {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
            (state >> 33) as u8
        })
        .collect();
    fs::write(a.join("big.bin"), &big).unwrap();
    ok(&a, &["status"]);

    let bare = dir.0.join("bare");
    let first = ok(&a, &["sync", "push", bare.to_str().unwrap()]);
    let first_count = count_objects(&first);
    assert!(
        first_count > 50,
        "first push should carry the file: {first}"
    );

    // One inserted line: the second push is a handful of chunks,
    // not another copy of the file.
    big.insert(0, b'\n');
    big.splice(0..1, b"inserted line\n".iter().copied());
    fs::write(a.join("big.bin"), &big).unwrap();
    ok(&a, &["status"]);
    let second = ok(&a, &["sync", "push", bare.to_str().unwrap()]);
    let second_count = count_objects(&second);
    assert!(
        second_count <= 12,
        "one-line edit synced {second_count} objects (first push {first_count}): {second}"
    );

    // Clone from the bare remote; edit there; push; the original
    // pulls the change into its worktree.
    let b = dir.0.join("b");
    ok(&a, &["clone", bare.to_str().unwrap(), b.to_str().unwrap()]);
    assert_eq!(fs::read(b.join("big.bin")).unwrap(), big);
    let mut edited = b"inserted line\n".to_vec();
    edited.extend_from_slice(&fs::read(b.join("big.bin")).unwrap()[b"inserted line\n".len()..]);
    edited.extend_from_slice(b"tail line\n");
    fs::write(b.join("big.bin"), &edited).unwrap();
    ok(&b, &["status"]);
    ok(&b, &["sync", "push", bare.to_str().unwrap()]);
    let pull = ok(&a, &["sync", "pull", bare.to_str().unwrap()]);
    assert!(
        pull.contains("fetched") || pull.contains("fast-forward"),
        "{pull}"
    );
    assert_eq!(fs::read(a.join("big.bin")).unwrap(), edited);
}

#[test]
fn pull_reports_same_line_conflicts_instead_of_corrupting() {
    let dir = TempDir::new("conflict");
    let a = dir.0.join("a");
    fs::create_dir_all(&a).unwrap();
    ok(&a, &["init"]);
    write(&a.join("f.txt"), "base\n");
    ok(&a, &["status"]);
    let bare = dir.0.join("bare");
    ok(&a, &["sync", "push", bare.to_str().unwrap()]);

    let b = dir.0.join("b");
    ok(&a, &["clone", bare.to_str().unwrap(), b.to_str().unwrap()]);

    write(&a.join("f.txt"), "from a\n");
    ok(&a, &["status"]);
    ok(&a, &["sync", "push", bare.to_str().unwrap()]);

    write(&b.join("f.txt"), "from b\n");
    ok(&b, &["status"]);
    let out = run(&b, &["sync", "pull", bare.to_str().unwrap()]);
    assert!(!out.status.success(), "conflicting pull must fail");
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(
        stderr.contains("f.txt"),
        "conflict names the path: {stderr}"
    );
    // Both sides' lines are in the file, between markers.
    assert_eq!(
        read(&b.join("f.txt")),
        "<<<<<<< workspace 'main'\nfrom b\n=======\nfrom a\n>>>>>>> the remote\n"
    );
    // Nothing is recorded while a marker is left, and a second merge
    // waits for this one.
    let status = ok(&b, &["status"]);
    assert!(status.contains("conflict markers left in"), "{status}");
    let out = run(&b, &["sync", "pull", bare.to_str().unwrap()]);
    assert!(!out.status.success(), "a second merge must wait");

    // Resolving and running anything records the merge with both
    // parents, so the push fast-forwards over a's snapshot.
    write(&b.join("f.txt"), "from both\n");
    ok(&b, &["status"]);
    let log = ok(&b, &["log"]);
    assert!(log.contains("parents:"), "merge snapshot: {log}");
    ok(&b, &["sync", "push", bare.to_str().unwrap()]);
    ok(&a, &["sync", "pull", bare.to_str().unwrap()]);
    assert_eq!(read(&a.join("f.txt")), "from both\n");
}

#[test]
fn merge_abort_puts_the_worktree_back() {
    let dir = TempDir::new("abort");
    ok(&dir.0, &["init"]);
    write(&dir.0.join("f.txt"), "l1\nl2\nl3\n");
    ok(&dir.0, &["status"]);
    ok(&dir.0, &["workspace", "new", "feat"]);
    let feat = dir.0.join(".workspaces/feat");
    write(&feat.join("f.txt"), "l1\nFEAT\nl3\n");
    write(&feat.join("new.txt"), "only in feat\n");
    ok(&feat, &["status"]);
    write(&dir.0.join("f.txt"), "l1\nMAIN\nl3\n");
    ok(&dir.0, &["status"]);

    let out = run(&dir.0, &["merge", "feat"]);
    assert!(!out.status.success(), "conflicting merge must fail");
    assert!(read(&dir.0.join("f.txt")).contains("<<<<<<< workspace 'main'\nMAIN\n=======\nFEAT\n"));
    assert!(
        dir.0.join("new.txt").exists(),
        "the merged part is checked out"
    );

    ok(&dir.0, &["merge", "--abort"]);
    assert_eq!(read(&dir.0.join("f.txt")), "l1\nMAIN\nl3\n");
    assert!(
        !dir.0.join("new.txt").exists(),
        "abort removes what the merge added"
    );
    let out = run(&dir.0, &["merge", "--abort"]);
    assert!(!out.status.success(), "nothing left to abort");
    // The workspace merges again from scratch.
    let out = run(&dir.0, &["merge", "feat"]);
    assert!(!out.status.success());
}

#[test]
fn output_into_a_closed_pipe_is_not_a_panic() {
    let dir = TempDir::new("pipe");
    ok(&dir.0, &["init"]);
    for i in 0..1000 {
        write(&dir.0.join("f.txt"), &format!("{i}\n"));
        ok(&dir.0, &["snapshot"]);
    }
    let mut child = Command::new(bin())
        .current_dir(&dir.0)
        .arg("log")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let out = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!stderr.contains("panicked"), "{stderr}");
    assert!(out.status.success(), "{stderr}");
}

#[test]
fn check_runs_only_relevant_suites_and_caches() {
    let dir = TempDir::new("check");
    ok(&dir.0, &["init"]);
    let fakebin = dir.0.join("fakebin");
    fs::create_dir_all(&fakebin).unwrap();
    let ruff = fakebin.join("ruff");
    fs::write(&ruff, "#!/bin/sh\necho fake-ruff-ok\n").unwrap();
    fs::set_permissions(&ruff, fs::Permissions::from_mode(0o755)).unwrap();
    write(&dir.0.join("pyproject.toml"), "[tool.ruff]\n");
    write(&dir.0.join("app.py"), "x = 1\n");

    let path = format!(
        "{}:{}",
        fakebin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let first = run_env(&dir.0, &["check"], &[("PATH", &path)]);
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let out = String::from_utf8_lossy(&first.stdout).into_owned();
    assert!(out.contains("python-ruff"), "{out}");
    assert!(
        !out.contains("rust-test"),
        "python change must not run rust: {out}"
    );

    let second = run_env(&dir.0, &["check"], &[("PATH", &path)]);
    let out = String::from_utf8_lossy(&second.stdout).into_owned();
    assert!(
        out.contains("cached"),
        "second run should hit the cache: {out}"
    );
    assert!(out.contains("fake-ruff-ok"), "cached output replays: {out}");
}

#[test]
fn cargo_jobs_get_a_persistent_target_dir() {
    let dir = TempDir::new("cargoenv");
    ok(&dir.0, &["init"]);
    let fakebin = dir.0.join("fakebin");
    fs::create_dir_all(&fakebin).unwrap();
    let cargo = fakebin.join("cargo");
    fs::write(
        &cargo,
        "#!/bin/sh\nif [ \"$1\" = test ]; then printf %s \"$CARGO_TARGET_DIR\" > cargo-target-env.txt; fi\necho fake-cargo-ok\n",
    )
    .unwrap();
    fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).unwrap();
    write(
        &dir.0.join("Cargo.toml"),
        "[package]\nname=\"x\"\nversion=\"0.1.0\"\nedition=\"2021\"\n",
    );
    write(&dir.0.join("lib.rs"), "pub fn x() {}\n");
    write(&dir.0.join("pyproject.toml"), "[tool.ruff]\n");

    let path = format!(
        "{}:{}",
        fakebin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let out = run_env(&dir.0, &["check"], &[("PATH", &path)]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let recorded = read(&dir.0.join("cargo-target-env.txt"));
    assert!(
        recorded.contains(".speedrun/cache/cargo"),
        "cargo jobs should share a cached target dir, got {recorded:?}"
    );
    assert!(
        Path::new(&recorded).is_dir(),
        "target dir created: {recorded}"
    );
}

#[test]
fn artifact_cache_roundtrips_by_lockfile_key() {
    let dir = TempDir::new("artifacts");
    ok(&dir.0, &["init"]);
    write(&dir.0.join("bun.lock"), "{\"lock\":1}\n");
    write(&dir.0.join("node_modules/pkg/index.js"), "pkg-code\n");
    let key = ok(&dir.0, &["cache", "key", "bun.lock"]);
    let key = key.trim();
    ok(
        &dir.0,
        &["cache", "put", "nm", "--key", key, "node_modules"],
    );
    fs::remove_dir_all(dir.0.join("node_modules")).unwrap();
    ok(&dir.0, &["cache", "get", "nm", "--key", key, "."]);
    assert_eq!(read(&dir.0.join("node_modules/pkg/index.js")), "pkg-code\n");
    let list = ok(&dir.0, &["cache", "list"]);
    assert!(list.contains("nm"), "{list}");

    // A different lockfile is a different key: a miss, not stale data.
    write(&dir.0.join("bun.lock"), "{\"lock\":2}\n");
    let key2 = ok(&dir.0, &["cache", "key", "bun.lock"]);
    let out = run(&dir.0, &["cache", "get", "nm", "--key", key2.trim(), "."]);
    assert!(!out.status.success(), "changed lockfile must miss");
}

fn git(args: &[&str], dir: &Path) {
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
}

#[test]
fn git_import_export_roundtrip() {
    if Command::new("git")
        .arg("--version")
        .output()
        .map(|o| !o.status.success())
        .unwrap_or(true)
    {
        return; // git is an optional interop tool; core sync does not need it
    }
    let dir = TempDir::new("git");
    let src = dir.0.join("src");
    fs::create_dir_all(&src).unwrap();
    git(&["init", "-q"], &src);
    git(&["config", "user.email", "t@example.com"], &src);
    git(&["config", "user.name", "Tester"], &src);
    write(&src.join("dir/f.txt"), "alpha\nbeta\n");
    git(&["add", "-A"], &src);
    git(&["commit", "-qm", "initial"], &src);
    let orig_out = Command::new("git")
        .args([
            "-C",
            src.to_str().unwrap(),
            "symbolic-ref",
            "--short",
            "HEAD",
        ])
        .output()
        .unwrap();
    let orig_branch = String::from_utf8_lossy(&orig_out.stdout).trim().to_string();
    git(&["checkout", "-qb", "feature/x"], &src);
    write(&src.join("feat.txt"), "feature\n");
    git(&["add", "-A"], &src);
    git(&["commit", "-qm", "feature work"], &src);
    git(&["checkout", "-q", &orig_branch], &src);

    let work = dir.0.join("work");
    fs::create_dir_all(&work).unwrap();
    ok(&work, &["init"]);
    ok(&work, &["import-git", src.to_str().unwrap()]);
    assert_eq!(read(&work.join("dir/f.txt")), "alpha\nbeta\n");
    let feature = work.join(".workspaces/feature-x");
    assert_eq!(read(&feature.join("feat.txt")), "feature\n");

    write(&work.join("dir/f.txt"), "alpha2\nbeta\n");
    ok(&work, &["status"]);
    let bare = dir.0.join("exported.git");
    ok(&work, &["export-git", bare.to_str().unwrap()]);
    // The exported branch for the main workspace may carry the
    // original git branch name (master/main); whichever branch
    // holds dir/f.txt must hold the new content, and feature/x
    // must survive the round trip under its real name.
    let branches_out = Command::new("git")
        .args([
            "-C",
            bare.to_str().unwrap(),
            "branch",
            "--format=%(refname:short)",
        ])
        .output()
        .unwrap();
    let branches: Vec<String> = String::from_utf8_lossy(&branches_out.stdout)
        .lines()
        .map(|l| l.trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();
    assert!(
        branches.iter().any(|b| b == "feature/x"),
        "branches: {branches:?}"
    );
    let mut found = false;
    for b in &branches {
        let shown = Command::new("git")
            .args([
                "-C",
                bare.to_str().unwrap(),
                "show",
                &format!("{b}:dir/f.txt"),
            ])
            .output()
            .unwrap();
        if shown.status.success() && String::from_utf8_lossy(&shown.stdout) == "alpha2\nbeta\n" {
            found = true;
        }
    }
    assert!(found, "no exported branch contains the edit: {branches:?}");

    // A fresh export's HEAD names the main workspace's branch, so a
    // plain clone checks the edit out.
    let clone = dir.0.join("cloned");
    git(
        &[
            "clone",
            "-q",
            bare.to_str().unwrap(),
            clone.to_str().unwrap(),
        ],
        &dir.0,
    );
    assert_eq!(read(&clone.join("dir/f.txt")), "alpha2\nbeta\n");
}

#[test]
fn gitlink_entries_survive_import_and_export() {
    if Command::new("git")
        .arg("--version")
        .output()
        .map(|o| !o.status.success())
        .unwrap_or(true)
    {
        return;
    }
    let dir = TempDir::new("gitlink");
    // A tiny repo to act as the submodule.
    let sub_src = dir.0.join("sub-src");
    fs::create_dir_all(&sub_src).unwrap();
    git(&["init", "-q"], &sub_src);
    git(&["config", "user.email", "t@example.com"], &sub_src);
    git(&["config", "user.name", "Tester"], &sub_src);
    write(&sub_src.join("code.txt"), "submodule code\n");
    git(&["add", "-A"], &sub_src);
    git(&["commit", "-qm", "sub initial"], &sub_src);
    let sub_head = {
        let out = Command::new("git")
            .args(["-C", sub_src.to_str().unwrap(), "rev-parse", "HEAD"])
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    };
    assert_eq!(sub_head.len(), 40);

    let src = dir.0.join("src");
    fs::create_dir_all(&src).unwrap();
    git(&["init", "-q"], &src);
    git(&["config", "user.email", "t@example.com"], &src);
    git(&["config", "user.name", "Tester"], &src);
    write(&src.join("top.txt"), "top\n");
    git(&["add", "-A"], &src);
    git(&["commit", "-qm", "initial"], &src);
    let out = Command::new("git")
        .args([
            "-C",
            src.to_str().unwrap(),
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            "-q",
            sub_src.to_str().unwrap(),
            "sub",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "submodule add: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    git(&["commit", "-qm", "add submodule"], &src);

    let work = dir.0.join("work");
    fs::create_dir_all(&work).unwrap();
    ok(&work, &["init"]);
    ok(&work, &["import-git", src.to_str().unwrap()]);
    assert!(work.join(".gitmodules").exists(), ".gitmodules imported");
    assert!(
        work.join("sub").is_dir(),
        "gitlink checks out as a directory"
    );

    let bare = dir.0.join("exported.git");
    ok(&work, &["export-git", bare.to_str().unwrap()]);
    // The exported branch for the main workspace may carry the
    // source repo's own branch name (master/main); search them all.
    let branches = Command::new("git")
        .args([
            "-C",
            bare.to_str().unwrap(),
            "branch",
            "--format=%(refname:short)",
        ])
        .output()
        .unwrap();
    let mut found = false;
    for b in String::from_utf8_lossy(&branches.stdout).lines() {
        let listing = Command::new("git")
            .args(["-C", bare.to_str().unwrap(), "ls-tree", b.trim()])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&listing.stdout).into_owned();
        if text.contains(&format!("160000 commit {sub_head}\tsub")) {
            found = true;
        }
    }
    assert!(found, "exported gitlink must keep the submodule sha");
}

#[test]
fn tracked_but_ignored_files_survive_import_and_edits() {
    if Command::new("git")
        .arg("--version")
        .output()
        .map(|o| !o.status.success())
        .unwrap_or(true)
    {
        return;
    }
    let dir = TempDir::new("tracked-ignored");
    let src = dir.0.join("src");
    fs::create_dir_all(&src).unwrap();
    git(&["init", "-q"], &src);
    git(&["config", "user.email", "t@example.com"], &src);
    git(&["config", "user.name", "Tester"], &src);
    write(&src.join(".gitignore"), "secret.txt\nignored-dir/\n");
    write(&src.join("secret.txt"), "force-added\n");
    write(&src.join("ignored-dir/kept.txt"), "also force-added\n");
    write(&src.join("normal.txt"), "normal\n");
    git(
        &[
            "add",
            "-f",
            ".gitignore",
            "secret.txt",
            "ignored-dir/kept.txt",
            "normal.txt",
        ],
        &src,
    );
    git(&["commit", "-qm", "initial"], &src);

    let work = dir.0.join("work");
    fs::create_dir_all(&work).unwrap();
    ok(&work, &["init"]);
    ok(&work, &["import-git", src.to_str().unwrap()]);
    assert_eq!(read(&work.join("secret.txt")), "force-added\n");

    // Status must not drop tracked-but-ignored files.
    let out = ok(&work, &["status"]);
    assert!(
        out.contains("clean"),
        "tracked-but-ignored files must not snapshot as deletions: {out}"
    );
    assert!(!out.contains("deleted"), "{out}");

    // Editing one is a normal modification, not a resurrection.
    write(&work.join("secret.txt"), "edited\n");
    let out = ok(&work, &["status"]);
    assert!(out.contains("modified secret.txt"), "{out}");
}
