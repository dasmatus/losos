//! `speedrun mirror` and `speedrun serve` against real git, as a
//! Repos server uses them. Every check compares git's own view of the
//! repositories, so "the same SHA-1" means git says so.

mod awkward;
mod sandbox;

use crate::common::Budget;
use sandbox::{Git, Sandbox, Speedrun};
use std::fs;
use tear_pbt::prelude::*;

#[tear_pbt::test(runs = 3)]
fn export_gives_back_every_sha1() {
    property(Extra::lines(), |_cx, extra| {
        let t = Sandbox::new("roundtrip");
        let src = t.awkward_repo(&extra);
        let store = t.path().join("store");
        let out = Speedrun::new(t.path()).ok(&["mirror", "import", "--store", "store", "src.git"]);
        assert!(out.contains("object(s)"), "{out}");
        let rebuilt = t.path().join("rebuilt.git");
        Speedrun::new(t.path()).ok(&["mirror", "export", "--store", "store", "rebuilt.git"]);
        assert_eq!(Git::new(&src).refs(), Git::new(&rebuilt).refs());
        assert!(Git::new(&src).refs().contains("refs/pull/1/head"));
        assert_eq!(
            Git::new(&rebuilt).run(&["symbolic-ref", "HEAD"]).trim(),
            "refs/heads/main"
        );
        Git::new(&rebuilt).run(&["fsck", "--strict", "--no-progress"]);
        // The signature header came back byte for byte.
        assert!(Git::new(&rebuilt)
            .run(&["cat-file", "commit", "main"])
            .contains("gpgsig -----BEGIN"));
        // Branches are workspaces: HEAD's is main, the rest by name.
        let map = fs::read_to_string(store.join("git-map")).unwrap();
        assert!(map.contains("main\tmain"), "{map}");
        assert!(map.contains("feature/x\tfeature-x"), "{map}");
    })
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}

#[tear_pbt::test(runs = 3)]
fn import_reads_only_what_is_new() {
    property(Extra::lines(), |_cx, extra| {
        let t = Sandbox::new("incremental");
        let src = t.awkward_repo(&extra);
        Speedrun::new(t.path()).ok(&["mirror", "import", "--store", "store", "src.git"]);
        let again =
            Speedrun::new(t.path()).ok(&["mirror", "import", "--store", "store", "src.git"]);
        assert!(again.starts_with("imported 0 object(s)"), "{again}");
        // One new commit: a blob, a tree, a commit.
        let work = t.path().join("work");
        fs::write(work.join("new.txt"), "new\n").unwrap();
        Git::new(&work).run(&["add", "new.txt"]);
        Git::new(&work).run(&["commit", "-qm", "new"]);
        Git::new(&work).run(&["push", "-q", src.to_str().unwrap(), "HEAD:refs/heads/main"]);
        let more = Speedrun::new(t.path()).ok(&["mirror", "import", "--store", "store", "src.git"]);
        assert!(more.starts_with("imported 3 object(s)"), "{more}");
        // A deleted branch leaves the store too.
        Git::new(&src).run(&["update-ref", "-d", "refs/heads/feature/x"]);
        Speedrun::new(t.path()).ok(&["mirror", "import", "--store", "store", "src.git"]);
        Speedrun::new(t.path()).ok(&["mirror", "export", "--store", "store", "again.git"]);
        assert_eq!(
            Git::new(&src).refs(),
            Git::new(&t.path().join("again.git")).refs()
        );
    })
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}

#[tear_pbt::test(runs = 3)]
fn a_speedrun_push_reaches_git_and_a_stale_one_is_refused() {
    property(Extra::lines(), |_cx, extra| {
        let t = Sandbox::new("receive");
        let src = t.awkward_repo(&extra);
        Speedrun::new(t.path()).ok(&["mirror", "import", "--store", "store", "src.git"]);
        // A speedrun clone of the store, one edit, sent as `sync push`
        // would over HTTP: the update line, then the pack, through
        // `serve receive`, the server half.
        Speedrun::new(t.path()).ok(&["clone", "store", "client"]);
        let client = t.path().join("client");
        fs::write(client.join("from-speedrun.txt"), "hello\n").unwrap();
        Speedrun::new(&client).ok(&["snapshot"]);
        Speedrun::new(&client).ok(&["sync", "push", t.path().join("bare").to_str().unwrap()]);
        let pushed = fs::read_to_string(t.path().join("bare/refs/workspaces/main")).unwrap();
        let old = fs::read_to_string(t.path().join("store/refs/workspaces/main")).unwrap();
        let refs_out = Speedrun::new(t.path()).ok(&["serve", "refs", "--store", "store"]);
        assert!(
            refs_out.contains(&format!("main {}", old.trim())),
            "{refs_out}"
        );
        // What the server lacks: everything the bare copy has, as a pack
        // the client would send (upload from the bare copy).
        let pack = Speedrun::new(t.path()).run(
            &["serve", "upload", "--store", "bare"],
            format!("want {}\nhave {}\n\n", pushed.trim(), old.trim()).as_bytes(),
        );
        assert!(pack.status.success());
        let mut body = format!("update main {} {}\n\n", old.trim(), pushed.trim()).into_bytes();
        body.extend_from_slice(&pack.stdout);
        let answer = Speedrun::new(t.path()).run(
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
        let log = Git::new(&src).run(&["log", "--format=%an %s", "-2", "main"]);
        assert!(log.starts_with("Cy speedrun: auto-snapshot"), "{log}");
        assert!(log.contains("Ana signed"), "{log}");
        assert_eq!(
            Git::new(&src).run(&["show", "main:from-speedrun.txt"]),
            "hello\n"
        );
        // The same update again is stale now.
        let again = Speedrun::new(t.path()).run(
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
    })
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}

#[tear_pbt::test(runs = 3)]
fn a_lost_export_is_rebuilt_from_the_store() {
    property(Extra::lines(), |_cx, extra| {
        let t = Sandbox::new("rebuild");
        let src = t.awkward_repo(&extra);
        let before = Git::new(&src).refs();
        Speedrun::new(t.path()).ok(&["mirror", "import", "--store", "store", "src.git"]);
        fs::remove_dir_all(&src).unwrap();
        Speedrun::new(t.path()).ok(&["mirror", "export", "--store", "store", "src.git"]);
        assert_eq!(before, Git::new(&src).refs());
        Git::new(&src).run(&["fsck", "--strict", "--no-progress"]);
    })
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}

/// Extra commits on a branch of their own before the mirror reads.
enum Extra {}

impl Extra {
    fn lines() -> Gen<Vec<String>> {
        gens::vec(gens::string_of(gens::char_range(' '..='~'), 0..=12), 0..=3)
    }
}
