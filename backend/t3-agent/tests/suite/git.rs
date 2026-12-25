//! Git on both ends of one working tree.

use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::process::Command;

use super::stage::Stage;

fn git(stage: &Stage, words: &[&str]) -> String {
    let output = Command::new("git")
        .args(["-c", "user.name=Owner", "-c", "user.email=owner@localhost"])
        .args(words)
        .current_dir(stage.on_edge(""))
        .env("HOME", stage.on_edge(".."))
        .output()
        .unwrap();
    assert!(output.status.success(), "{words:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap()
}

/// What T3 Code does after each turn, while the agent goes on committing.
#[test]
fn the_edges_git_agrees_after_every_turn() {
    let stage = Stage::new();
    git(&stage, &["init", "--quiet", "--initial-branch=main"]);
    fs::write(stage.on_edge("first"), "1\n").unwrap();
    git(&stage, &["add", "--all"]);
    git(&stage, &["commit", "--quiet", "--message=first"]);
    let script = "git config user.name Agent; git config user.email agent@localhost; \
        while read n; do echo $n > file$n; echo $n >> first; git add --all; \
        git commit --quiet --message=turn$n; git gc --quiet; \
        echo dirty$n >> first; git rev-parse HEAD; done";
    let mut shim = stage.claude(script).spawn().unwrap();
    let mut input = shim.stdin.take().unwrap();
    let mut output = BufReader::new(shim.stdout.take().unwrap()).lines();
    for turn in 0..5 {
        writeln!(input, "{turn}").unwrap();
        let head = output.next().unwrap().unwrap();
        assert_eq!(git(&stage, &["rev-parse", "HEAD"]).trim(), head);
        assert_eq!(git(&stage, &["status", "--porcelain"]), " M first\n");
        let diff = git(&stage, &["diff"]);
        assert!(diff.contains(&format!("+dirty{turn}")), "{diff}");
        git(&stage, &["fsck", "--strict"]);
        // A checkpoint of T3 Code's is a ref the agent's git keeps.
        let name = format!("refs/t3/checkpoints/{turn}");
        git(&stage, &["update-ref", &name, "HEAD"]);
    }
    drop(input);
    assert!(shim.wait().unwrap().success());
    assert_eq!(git(&stage, &["rev-list", "--count", "HEAD"]), "6\n");
    git(&stage, &["fsck", "--strict"]);
    let there = Command::new("git")
        .args(["for-each-ref", "--format=%(refname)", "refs/t3"])
        .current_dir(stage.on_worker(""))
        .output()
        .unwrap();
    let there = String::from_utf8(there.stdout).unwrap();
    // The last ref came after the last input; the others are all there.
    assert!(there.lines().count() >= 4, "{there}");
}

/// T3 Code gives a thread its own worktree, whose git folder lies in the
/// project it came from.
#[test]
fn a_worktree_brings_its_git_folder() {
    let stage = Stage::new();
    git(&stage, &["init", "--quiet", "--initial-branch=main"]);
    git(
        &stage,
        &["commit", "--quiet", "--allow-empty", "--message=first"],
    );
    git(
        &stage,
        &["worktree", "add", "--quiet", "-b", "side", "../trees/one"],
    );
    // A relative path, as the two homes of this test lie in two places.
    let tree = stage.on_edge("../trees/one");
    fs::write(tree.join(".git"), "gitdir: ../../work/.git/worktrees/one\n").unwrap();
    let script = "echo 1 > made; git add --all; \
        git -c user.name=Agent -c user.email=agent@localhost commit --quiet --message=side; \
        git rev-parse HEAD";
    let output = stage.claude(script).current_dir(&tree).output().unwrap();
    let words = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{words}");
    let head = String::from_utf8(output.stdout).unwrap();
    assert_eq!(git(&stage, &["rev-parse", "side"]), head);
    git(&stage, &["cat-file", "-e", "side:made"]);
    assert!(tree.join("made").exists());
    // The project's own files are none of this session's business.
    assert!(stage.on_worker(".git").exists());
    assert_eq!(fs::read_dir(stage.on_worker("")).unwrap().count(), 1);
    let mut status = Command::new("git");
    let status = status.args(["status", "--porcelain"]).current_dir(&tree);
    let status = status.output().unwrap();
    assert_eq!(String::from_utf8(status.stdout).unwrap(), "");
}
