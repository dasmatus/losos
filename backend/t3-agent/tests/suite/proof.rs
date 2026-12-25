//! Who may talk to a worker, and what is left when a connection is gone.

use std::fs;
use std::io::{Read as _, Write as _};
use std::net::TcpStream;

use losos_t3_core::DoorSide;

use super::door::Door;
use super::stage::Stage;

#[test]
fn a_box_with_another_secret_is_not_used() {
    let stage = Stage::with("another token", |_| {});
    let output = stage.claude("echo ran > ran").output().unwrap();
    assert_eq!(output.status.code(), Some(69));
    assert_eq!(output.stdout, b"");
    let words = String::from_utf8(output.stderr).unwrap();
    assert_eq!(words, "claude: no box answers\n");
    assert!(!stage.on_edge("ran").exists());
}

#[test]
fn a_door_with_another_secret_is_hung_up_on() {
    let stage = Stage::new();
    assert!(Door::dial(stage.address(), Stage::secret("another token")).is_err());
    // One that goes on although it cannot check the worker.
    let mut stream = TcpStream::connect(stage.address()).unwrap();
    let door = DoorSide::new(Stage::secret("another token"), [1; 32]);
    stream.write_all(&door.hello()).unwrap();
    stream.read_exact(&mut [0; 64]).unwrap();
    stream.write_all(&[1; 32]).unwrap();
    let mut rest = Vec::new();
    let _ = stream.read_to_end(&mut rest);
    assert_eq!(rest, b"");
}

#[test]
fn a_dropped_connection_ends_everything() {
    let stage = Stage::new();
    // One child in a session of its own, and an agent deaf to the request.
    let script = "trap '' TERM; setsid sleep 60 & echo \"$$ $!\"; while :; do sleep 0.1; done";
    let mut shim = stage.claude(script).spawn().unwrap();
    let mut words = Vec::new();
    let mut output = shim.stdout.take().unwrap();
    while !words.ends_with(b"\n") {
        let mut byte = [0];
        output.read_exact(&mut byte).unwrap();
        words.extend(byte);
    }
    let words = String::from_utf8(words).unwrap();
    let left: Vec<String> = words
        .split_whitespace()
        .map(|process| format!("/proc/{process}"))
        .collect();
    assert!(left.iter().all(|process| fs::metadata(process).is_ok()));
    stage.door().cut();
    let output = shim.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(69));
    let words = String::from_utf8(output.stderr).unwrap();
    assert!(words.contains("is gone"), "{words}");
    Stage::until("both processes end", || {
        left.iter().all(|process| fs::metadata(process).is_err())
    });
}

#[test]
fn a_killed_shim_takes_its_agent_with_it() {
    let stage = Stage::new();
    let mut shim = stage.claude("echo $$; exec sleep 60").spawn().unwrap();
    let mut words = [0; 3];
    shim.stdout.take().unwrap().read_exact(&mut words).unwrap();
    shim.kill().unwrap();
    shim.wait().unwrap();
    let marks = stage.on_worker("../.cache/losos-t3/open");
    assert!(marks.exists());
    let running = || {
        fs::read_dir("/proc").unwrap().flatten().any(|entry| {
            let line = fs::read(entry.path().join("environ")).unwrap_or_default();
            let home = stage.on_worker("..");
            let home = fs::canonicalize(home).unwrap();
            let home = format!("HOME={}\0", home.display());
            line.windows(home.len()).any(|part| part == home.as_bytes())
        })
    };
    Stage::until("the agent ends", || !running());
}
