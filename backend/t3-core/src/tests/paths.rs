use super::Some as Test;
use crate::{Broken, FilePath, Order, Root, Roots, Sort};
use std::prelude::v1::*;

struct Session;

impl Session {
    fn roots() -> Roots {
        let mut roots = Roots::new(Test::path("/home/coder"));
        for (path, sort) in [
            ("/home/coder/a", Sort::Project),
            ("/home/coder/main/.git", Sort::Git),
            ("/home/coder/.codex", Sort::Agent),
            ("/home/coder/.claude.json", Sort::File),
        ] {
            roots
                .add(Root::new(Test::path(path), sort))
                .expect("below home");
        }
        roots
    }

    fn skips(path: &str, folder: bool) -> bool {
        Self::roots().skips(&Test::path(path), folder)
    }
}

#[test]
fn a_path_cannot_name_another_place() {
    for path in [
        "a", "", "/", "/a/", "/a//b", "/a/../b", "/a/./b", "/..", "/a\0b",
    ] {
        assert!(FilePath::new(path).is_err(), "{path:?}");
    }
    assert!(FilePath::new("/".repeat(5000)).is_err());
    assert!(Test::path("/a").child(b"..").is_err());
    assert!(Test::path("/a").child(b"b/../../c").is_err());
    assert_eq!(Test::path("/a/...").name(), b"...");
}

#[test]
fn only_the_sessions_folders_count() {
    let roots = Session::roots();
    let found = roots
        .locate(&Test::path("/home/coder/a/b/c"))
        .expect("in the project");
    assert_eq!((found.root(), found.inside()), (0, &b"b/c"[..]));
    let settings = roots
        .locate(&Test::path("/home/coder/.claude.json"))
        .expect("the file");
    assert_eq!(
        (settings.root(), settings.inside()),
        (3, &b".claude.json"[..])
    );
    for path in [
        "/home/coder/ab",
        "/home/coder/a",
        "/home/coder",
        "/home/coder/.ssh/id",
        "/home/coder/.claude.json/x",
        "/etc/passwd",
    ] {
        let outside = roots.locate(&Test::path(path));
        assert!(matches!(outside, Err(Broken::Outside(_))), "{path}");
    }
}

#[test]
fn neither_the_home_nor_what_is_outside_is_shared() {
    let mut roots = Session::roots();
    for path in ["/home/coder", "/etc", "/home/other/a"] {
        assert!(roots
            .add(Root::new(Test::path(path), Sort::Project))
            .is_err());
    }
    assert!(roots.covers(&Test::path("/home/coder/a/sub")));
    assert!(!roots.covers(&Test::path("/home/coder/a/node_modules/x")));
    assert!(!roots.covers(&Test::path("/home/coder/b")));
}

#[test]
fn what_can_be_made_again_is_left_out() {
    assert!(Session::skips("/home/coder/a/node_modules", true));
    assert!(Session::skips("/home/coder/a/x/target/debug/y", false));
    assert!(
        !Session::skips("/home/coder/a/target", false),
        "a file of that name"
    );
    assert!(!Session::skips("/home/coder/a/src/targets/x", false));
    let kept = Root::new(Test::path("/home/coder/a"), Sort::Project).keeping(["x/target".into()]);
    let mut roots = Roots::new(Test::path("/home/coder"));
    roots.add(kept).expect("below home");
    assert!(!roots.skips(&Test::path("/home/coder/a/x/target/y"), false));
    assert!(roots.skips(&Test::path("/home/coder/a/target/y"), false));
}

#[test]
fn in_a_git_folder_only_locks_are_left_out() {
    assert!(Session::skips("/home/coder/a/.git/index.lock", false));
    assert!(!Session::skips("/home/coder/a/Cargo.lock", false));
    assert!(!Session::skips(
        "/home/coder/a/.git/refs/heads/target/x",
        false
    ));
    assert!(Session::skips("/home/coder/main/.git/HEAD.lock", false));
    assert!(!Session::skips(
        "/home/coder/main/.git/refs/heads/target",
        true
    ));
}

#[test]
fn an_agent_keeps_its_locks_and_codex_its_databases() {
    for name in [
        "state_5.sqlite",
        "state_5.sqlite-wal",
        "x.lock",
        "tmp/arg0",
        "log/x",
    ] {
        assert!(
            Session::skips(&std::format!("/home/coder/.codex/{name}"), false),
            "{name}"
        );
    }
    for name in [
        "auth.json",
        "sessions/2026/12/25/log.jsonl",
        "opencode.db-wal",
    ] {
        assert!(
            !Session::skips(&std::format!("/home/coder/.codex/{name}"), false),
            "{name}"
        );
    }
}

#[test]
fn a_folder_of_its_own_is_left_out_of_the_one_around_it() {
    let mut roots = Session::roots();
    let main = Root::new(Test::path("/home/coder/main"), Sort::Project);
    roots.add(main).expect("below home");
    assert!(roots.skips(&Test::path("/home/coder/main/.git"), true));
    let found = roots
        .locate(&Test::path("/home/coder/main/.git/HEAD"))
        .expect("there");
    assert_eq!((found.root(), found.inside()), (1, &b"HEAD"[..]));
}

#[test]
fn what_names_other_files_is_sent_after_them() {
    let order = |path| Order::present(&Test::path(path), false);
    assert!(order("/p/.git/objects/ab/cd") < order("/p/.git/refs/heads/main"));
    assert!(order("/p/.git/refs/heads/main") < order("/p/.git/HEAD"));
    assert!(order("/p/.git/objects/pack/x.pack") < order("/p/.git/objects/pack/x.idx"));
    assert_eq!(order("/p/index"), Order::Content);
    assert_eq!(order("/m/.git/worktrees/w/index"), Order::Heads);
    assert_eq!(
        Order::present(&Test::path("/p/.git/refs"), true),
        Order::Content
    );
}
