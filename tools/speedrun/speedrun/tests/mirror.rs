//! `speedrun mirror` and `speedrun serve` against real git: what LosOS
//! Repos relies on. Every check compares git's own view of the two
//! repositories, so "the same SHA-1" means git says so.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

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
            std::env::temp_dir().join(format!("speedrun-mirror-{tag}-{}-{n}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        TempDir(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn git(dir: &Path, args: &[&str]) -> String {
    git_in(dir, args, &[])
}

fn git_in(dir: &Path, args: &[&str], input: &[u8]) -> String {
    let mut child = Command::new("git")
        .current_dir(dir)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "Ana")
        .env("GIT_AUTHOR_EMAIL", "ana@example.org")
        .env("GIT_COMMITTER_NAME", "Ben")
        .env("GIT_COMMITTER_EMAIL", "ben@example.org")
        .env("GIT_AUTHOR_DATE", "1700000000 +0200")
        .env("GIT_COMMITTER_DATE", "1700000500 -0500")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn sr(dir: &Path, args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(bin())
        .current_dir(dir)
        .env("SPEEDRUN_TIME", "1700000000")
        .env("SPEEDRUN_AUTHOR", "Cy <cy@example.org>")
        .env_remove("RUST_LOG")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

fn sr_ok(dir: &Path, args: &[&str]) -> String {
    let out = sr(dir, args, b"");
    assert!(
        out.status.success(),
        "speedrun {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn refs(git_dir: &Path) -> String {
    git(
        git_dir,
        &[
            "for-each-ref",
            "--format=%(objectname) %(objecttype) %(refname)",
        ],
    )
}

/// A history with what a server meets: a merge, an annotated tag and a
/// light one, a commit whose committer and zones differ from its
/// author's, one in another encoding, a signature header, a symlink,
/// an executable, a submodule entry and a ref outside heads and tags.
fn awkward_repo(root: &Path) -> PathBuf {
    let work = root.join("work");
    fs::create_dir_all(&work).unwrap();
    git(&work, &["init", "-q", "-b", "main"]);
    fs::write(work.join("a.txt"), "one\n").unwrap();
    fs::write(work.join("run.sh"), "#!/bin/sh\n").unwrap();
    std::os::unix::fs::symlink("a.txt", work.join("link")).unwrap();
    git(&work, &["add", "."]);
    git(&work, &["update-index", "--chmod=+x", "run.sh"]);
    git(&work, &["commit", "-qm", "first"]);
    git(&work, &["checkout", "-qb", "feature/x"]);
    fs::write(work.join("a.txt"), "one\ntwo\n").unwrap();
    git(&work, &["commit", "-qam", "feature ünïcode"]);
    git(&work, &["checkout", "-q", "main"]);
    fs::create_dir_all(work.join("d/e")).unwrap();
    fs::write(work.join("d/e/f"), "deep\n").unwrap();
    git(&work, &["add", "."]);
    git(&work, &["commit", "-qm", "deep"]);
    git(&work, &["merge", "-q", "--no-edit", "feature/x"]);
    git(&work, &["tag", "-a", "v1", "-m", "release one"]);
    git(&work, &["tag", "light", "HEAD~1"]);
    git(
        &work,
        &[
            "-c",
            "i18n.commitEncoding=ISO-8859-1",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "latin",
        ],
    );
    // A submodule entry, written into the index by hand.
    git(
        &work,
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            "160000,1111111111111111111111111111111111111111,vendor/lib",
        ],
    );
    git(&work, &["commit", "-qm", "submodule"]);
    // A signed-looking commit, made with plumbing.
    let tree = git(&work, &["rev-parse", "HEAD^{tree}"]);
    let parent = git(&work, &["rev-parse", "HEAD"]);
    let body = format!(
        "tree {}\nparent {}\nauthor Ana <ana@example.org> 1700001000 +0545\ncommitter Ben <ben@example.org> 1700002000 -0330\ngpgsig -----BEGIN PGP SIGNATURE-----\n \n iQEz\n -----END PGP SIGNATURE-----\n\nsigned\n",
        tree.trim(),
        parent.trim()
    );
    let signed = git_in(
        &work,
        &["hash-object", "-t", "commit", "-w", "--stdin"],
        body.as_bytes(),
    );
    git(&work, &["update-ref", "refs/heads/main", signed.trim()]);
    git(&work, &["update-ref", "refs/pull/1/head", "feature/x"]);
    let bare = root.join("src.git");
    git(root, &["clone", "-q", "--mirror", "work", "src.git"]);
    bare
}

#[test]
fn export_gives_back_every_sha1() {
    let t = TempDir::new("roundtrip");
    let src = awkward_repo(&t.0);
    let store = t.0.join("store");
    let out = sr_ok(&t.0, &["mirror", "import", "--store", "store", "src.git"]);
    assert!(out.contains("object(s)"), "{out}");
    let rebuilt = t.0.join("rebuilt.git");
    sr_ok(
        &t.0,
        &["mirror", "export", "--store", "store", "rebuilt.git"],
    );
    assert_eq!(refs(&src), refs(&rebuilt));
    assert!(refs(&src).contains("refs/pull/1/head"));
    assert_eq!(
        git(&rebuilt, &["symbolic-ref", "HEAD"]).trim(),
        "refs/heads/main"
    );
    git(&rebuilt, &["fsck", "--strict", "--no-progress"]);
    // The signature header came back byte for byte.
    assert!(git(&rebuilt, &["cat-file", "commit", "main"]).contains("gpgsig -----BEGIN"));
    // Branches are workspaces: HEAD's is main, the rest by name.
    let map = fs::read_to_string(store.join("git-map")).unwrap();
    assert!(map.contains("main\tmain"), "{map}");
    assert!(map.contains("feature/x\tfeature-x"), "{map}");
}

#[test]
fn import_reads_only_what_is_new() {
    let t = TempDir::new("incremental");
    let src = awkward_repo(&t.0);
    sr_ok(&t.0, &["mirror", "import", "--store", "store", "src.git"]);
    let again = sr_ok(&t.0, &["mirror", "import", "--store", "store", "src.git"]);
    assert!(again.starts_with("imported 0 object(s)"), "{again}");
    // One new commit: a blob, a tree, a commit.
    let work = t.0.join("work");
    fs::write(work.join("new.txt"), "new\n").unwrap();
    git(&work, &["add", "new.txt"]);
    git(&work, &["commit", "-qm", "new"]);
    git(
        &work,
        &["push", "-q", src.to_str().unwrap(), "HEAD:refs/heads/main"],
    );
    let more = sr_ok(&t.0, &["mirror", "import", "--store", "store", "src.git"]);
    assert!(more.starts_with("imported 3 object(s)"), "{more}");
    // A deleted branch leaves the store too.
    git(&src, &["update-ref", "-d", "refs/heads/feature/x"]);
    sr_ok(&t.0, &["mirror", "import", "--store", "store", "src.git"]);
    sr_ok(&t.0, &["mirror", "export", "--store", "store", "again.git"]);
    assert_eq!(refs(&src), refs(&t.0.join("again.git")));
}

#[test]
fn a_speedrun_push_reaches_git_and_a_stale_one_is_refused() {
    let t = TempDir::new("receive");
    let src = awkward_repo(&t.0);
    sr_ok(&t.0, &["mirror", "import", "--store", "store", "src.git"]);
    // A speedrun clone of the store, one edit, sent as `sync push`
    // would over HTTP: the update line, then the pack, through
    // `serve receive`, the server half.
    sr_ok(&t.0, &["clone", "store", "client"]);
    let client = t.0.join("client");
    fs::write(client.join("from-speedrun.txt"), "hello\n").unwrap();
    sr_ok(&client, &["snapshot"]);
    sr_ok(
        &client,
        &["sync", "push", t.0.join("bare").to_str().unwrap()],
    );
    let pushed = fs::read_to_string(t.0.join("bare/refs/workspaces/main")).unwrap();
    let old = fs::read_to_string(t.0.join("store/refs/workspaces/main")).unwrap();
    let refs_out = sr_ok(&t.0, &["serve", "refs", "--store", "store"]);
    assert!(
        refs_out.contains(&format!("main {}", old.trim())),
        "{refs_out}"
    );
    // What the server lacks: everything the bare copy has, as a pack
    // the client would send (upload from the bare copy).
    let pack = sr(
        &t.0,
        &["serve", "upload", "--store", "bare"],
        format!("want {}\nhave {}\n\n", pushed.trim(), old.trim()).as_bytes(),
    );
    assert!(pack.status.success());
    let mut body = format!("update main {} {}\n\n", old.trim(), pushed.trim()).into_bytes();
    body.extend_from_slice(&pack.stdout);
    let answer = sr(
        &t.0,
        &[
            "serve",
            "receive",
            "--store",
            "store",
            "--git-dir",
            "src.git",
        ],
        &body,
    );
    assert_eq!(String::from_utf8_lossy(&answer.stdout), "ok main\n");
    // git sees it, and the earlier history kept its SHA-1s.
    let log = git(&src, &["log", "--format=%an %s", "-2", "main"]);
    assert!(log.starts_with("Cy speedrun: auto-snapshot"), "{log}");
    assert!(log.contains("Ana signed"), "{log}");
    assert_eq!(git(&src, &["show", "main:from-speedrun.txt"]), "hello\n");
    // The same update again is stale now.
    let again = sr(
        &t.0,
        &[
            "serve",
            "receive",
            "--store",
            "store",
            "--git-dir",
            "src.git",
        ],
        &body,
    );
    assert!(
        String::from_utf8_lossy(&again.stdout).starts_with("ng main"),
        "{}",
        String::from_utf8_lossy(&again.stdout)
    );
}

#[test]
fn a_lost_export_is_rebuilt_from_the_store() {
    let t = TempDir::new("rebuild");
    let src = awkward_repo(&t.0);
    let before = refs(&src);
    sr_ok(&t.0, &["mirror", "import", "--store", "store", "src.git"]);
    fs::remove_dir_all(&src).unwrap();
    sr_ok(&t.0, &["mirror", "export", "--store", "store", "src.git"]);
    assert_eq!(before, refs(&src));
    git(&src, &["fsck", "--strict", "--no-progress"]);
}
