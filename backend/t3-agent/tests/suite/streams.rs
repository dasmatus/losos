//! To T3 Code the shim is the agent: its streams, signals and end.

use std::fs;
use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::os::unix::process::ExitStatusExt as _;
use std::process::Command;
use std::thread;
use std::time::Duration;

use super::stage::Stage;

#[test]
fn every_byte_goes_through() {
    let stage = Stage::new();
    let mut shim = stage.claude("cat").spawn().unwrap();
    let bytes: Vec<u8> = (0..5_000_000_u32)
        .map(|at| (at ^ (at >> 7)).to_le_bytes()[0])
        .collect();
    let (mut input, sent) = (shim.stdin.take().unwrap(), bytes.clone());
    let writer = thread::spawn(move || input.write_all(&sent).unwrap());
    let output = shim.wait_with_output().unwrap();
    writer.join().unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stdout.len(), bytes.len());
    let wrong = output
        .stdout
        .iter()
        .zip(&bytes)
        .position(|(is, was)| is != was);
    assert_eq!(wrong, None);
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

#[test]
fn an_answer_does_not_wait_for_more() {
    let stage = Stage::new();
    let script = "while read line; do echo \"heard $line\"; done";
    let mut shim = stage.claude(script).spawn().unwrap();
    let mut input = shim.stdin.take().unwrap();
    let mut output = BufReader::new(shim.stdout.take().unwrap());
    for round in 0..50 {
        writeln!(input, "{round}").unwrap();
        let mut line = String::new();
        output.read_line(&mut line).unwrap();
        assert_eq!(line, format!("heard {round}\n"));
    }
    drop(input);
    assert_eq!(shim.wait().unwrap().code(), Some(0));
}

#[test]
fn the_end_is_the_agents() {
    let stage = Stage::new();
    let output = stage.claude("echo out; echo err >&2; exit 7").output();
    let output = output.unwrap();
    assert_eq!(output.status.code(), Some(7));
    assert_eq!(output.stdout, b"out\n");
    assert_eq!(output.stderr, b"err\n");
    let output = stage.claude("echo last; kill -SEGV $$").output().unwrap();
    assert_eq!(output.status.signal(), Some(11));
    assert_eq!(output.stdout, b"last\n");
}

#[test]
fn signals_reach_the_agent() {
    let stage = Stage::new();
    let caught = "trap 'echo caught; exit 5' TERM; echo ready; while :; do sleep 0.05; done";
    for (script, code, signal) in [
        (caught, Some(5), None),
        ("echo ready; exec sleep 60", None, Some(15)),
    ] {
        let mut shim = stage.claude(script).spawn().unwrap();
        let mut output = shim.stdout.take().unwrap();
        output.read_exact(&mut [0; 6]).unwrap();
        let id = shim.id().to_string();
        Command::new("kill").args(["-TERM", &id]).status().unwrap();
        let mut rest = String::new();
        output.read_to_string(&mut rest).unwrap();
        let status = shim.wait().unwrap();
        assert_eq!((status.code(), status.signal()), (code, signal), "{rest}");
        assert_eq!(rest == "caught\n", code.is_some());
    }
}

#[test]
fn a_version_is_answered_without_a_box() {
    let stage = Stage::new();
    let output = stage.shim("codex", &["--version"]).output().unwrap();
    assert_eq!(output.stdout, b"codex-cli 1.2.3\n");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stage.door().keys(), [""; 0]);
    // One nobody told the edge comes from the box.
    let agent = stage.on_edge("../../agents/claude");
    fs::write(agent, "#!/bin/sh\necho \"2.0 $1\"\n").unwrap();
    let output = stage.shim("claude", &["--version"]).output().unwrap();
    assert_eq!(output.stdout, b"2.0 --version\n");
}

#[test]
fn a_missing_agent_is_named_on_the_error_stream() {
    let stage = Stage::new();
    fs::remove_file(stage.on_edge("../../agents/opencode")).unwrap();
    let mut shim = stage.shim("opencode", &["run"]);
    let output = shim.env("PATH", "/nonexistent").output().unwrap();
    assert_eq!(output.status.code(), Some(69));
    assert_eq!(output.stdout, b"");
    let words = String::from_utf8(output.stderr).unwrap();
    assert!(words.contains("opencode does not start"), "{words}");
}

/// An agent that closes its output early, or leaves a child with it.
#[test]
fn an_agent_that_leaves_children_ends_as_soon_as_it_ends() {
    let stage = Stage::new();
    let start = std::time::Instant::now();
    let output = stage.claude("sleep 60 & echo $!; exit 3").output().unwrap();
    assert_eq!(output.status.code(), Some(3));
    assert!(start.elapsed() < Duration::from_secs(10));
    let child = String::from_utf8(output.stdout).unwrap();
    let child = format!("/proc/{}", child.trim());
    Stage::until("the child ends", || fs::metadata(&child).is_err());
}

#[test]
fn a_shim_nobody_reads_ends() {
    let stage = Stage::new();
    let mut shim = stage.claude("exec yes 2>/dev/null").spawn().unwrap();
    shim.stdout.take().unwrap().read_exact(&mut [0; 2]).unwrap();
    // The reader is gone: `yes` ends by a broken pipe, and so does the shim.
    assert!(!shim.wait().unwrap().success());
}
