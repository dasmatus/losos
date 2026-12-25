//! Which folders a session keeps in step, and how sessions share them.

use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};

use super::stage::Stage;

#[test]
fn codex_is_told_its_project_later() {
    let stage = Stage::new();
    fs::write(stage.on_edge("note"), "from the edge\n").unwrap();
    let place = stage.on_worker("");
    let place = place.display();
    let script = format!("read line; cat {place}/note; echo new > {place}/answer; echo done");
    let mut shim = stage.shim("codex", &[&script]);
    // As T3 Code starts it: in no particular folder.
    let mut shim = shim.current_dir("/").spawn().unwrap();
    assert!(!stage.on_worker("note").exists());
    let folder = stage.on_edge("");
    let folder = folder.to_str().unwrap().trim_end_matches('/');
    let line = format!(r#"{{"method":"thread/start","params":{{"cwd":"{folder}"}}}}"#);
    let mut input = shim.stdin.take().unwrap();
    writeln!(input, "{line}").unwrap();
    let mut output = BufReader::new(shim.stdout.take().unwrap()).lines();
    assert_eq!(output.next().unwrap().unwrap(), "from the edge");
    assert_eq!(output.next().unwrap().unwrap(), "done");
    assert_eq!(fs::read(stage.on_edge("answer")).unwrap(), b"new\n");
    assert!(shim.wait().unwrap().success());
    assert_eq!(stage.door().keys(), [""]);
}

#[test]
fn settings_and_transcripts_travel() {
    let stage = Stage::with("the token", |folder| {
        fs::create_dir(folder.join("edge/.claude")).unwrap();
        fs::write(folder.join("edge/.claude/login"), "secret\n").unwrap();
        fs::write(folder.join("edge/.claude.json"), "{}\n").unwrap();
        fs::write(folder.join("edge/.bashrc"), "private\n").unwrap();
    });
    let script = "cat ~/.claude/login ~/.claude.json; ls ~/.bashrc 2>/dev/null; \
        mkdir ~/.claude/projects; echo said > ~/.claude/projects/one; echo '{1}' > ~/.claude.json";
    let output = stage.claude(script).output().unwrap();
    assert_eq!(output.stdout, b"secret\n{}\n");
    let transcript = stage.on_edge("../.claude/projects/one");
    assert_eq!(fs::read(transcript).unwrap(), b"said\n");
    let settings = fs::read(stage.on_edge("../.claude.json")).unwrap();
    assert_eq!(settings, b"{1}\n");
}

#[test]
fn the_top_of_the_git_tree_is_the_project() {
    let stage = Stage::new();
    fs::create_dir_all(stage.on_edge(".git/refs")).unwrap();
    fs::write(stage.on_edge(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
    fs::create_dir(stage.on_edge("src")).unwrap();
    let mut shim = stage.claude("pwd; cat ../.git/HEAD; echo 1 > ../beside");
    let output = shim.current_dir(stage.on_edge("src")).output().unwrap();
    let there = stage.on_worker("src");
    let expected = format!("{}\nref: refs/heads/main\n", there.display());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), expected);
    assert!(stage.on_edge("beside").exists());
    let project = stage.on_edge("");
    let project = project.to_str().unwrap().trim_end_matches('/');
    assert_eq!(stage.door().keys(), [format!("{project} claude")]);
}

#[test]
fn two_sessions_in_one_project_see_each_other() {
    let stage = Stage::new();
    let script = "echo ready; read n; cat shared; echo 2 > shared; echo told; read n";
    let mut first = stage.claude(script).spawn().unwrap();
    let mut second = stage.claude(script).spawn().unwrap();
    let mut of_first = BufReader::new(first.stdout.take().unwrap()).lines();
    let mut of_second = BufReader::new(second.stdout.take().unwrap()).lines();
    assert_eq!(of_first.next().unwrap().unwrap(), "ready");
    assert_eq!(of_second.next().unwrap().unwrap(), "ready");
    fs::write(stage.on_edge("shared"), "1\n").unwrap();
    writeln!(first.stdin.as_ref().unwrap(), "go").unwrap();
    assert_eq!(of_first.next().unwrap().unwrap(), "1");
    assert_eq!(of_first.next().unwrap().unwrap(), "told");
    assert_eq!(fs::read(stage.on_edge("shared")).unwrap(), b"2\n");
    writeln!(second.stdin.as_ref().unwrap(), "go").unwrap();
    assert_eq!(of_second.next().unwrap().unwrap(), "2");
    drop((first.stdin.take(), second.stdin.take()));
    assert!(first.wait().is_ok() && second.wait().is_ok());
    assert_eq!(fs::read(stage.on_edge("shared")).unwrap(), b"2\n");
}
