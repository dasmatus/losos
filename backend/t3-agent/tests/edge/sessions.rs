use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};

use serde_json::Value;

use super::stage::Stage;

#[test]
fn a_session_runs_on_the_calmest_box_and_is_counted_until_it_ends() {
    let mut stage = Stage::new("calm");
    stage.work("den", "den");
    stage.work("loft", "loft");
    stage.load("den", 60);
    stage.load("loft", 10);
    let script = "read line; echo \"$line from $box\" > note; echo \"$box heard $line\"; exit 3";
    let mut shim = stage.claude(script).spawn().unwrap();
    Stage::until("the session is open", || stage.sessions("loft") == 1);
    assert_eq!(stage.sessions("den"), 0);

    writeln!(shim.stdin.take().unwrap(), "hello").unwrap();
    let mut words = String::new();
    let mut output = BufReader::new(shim.stdout.take().unwrap());
    output.read_line(&mut words).unwrap();
    assert_eq!(words, "loft heard hello\n");
    // The file came before the words did.
    let note = fs::read_to_string(stage.on_edge("note")).unwrap();
    assert_eq!(note, "hello from loft\n");
    assert_eq!(shim.wait().unwrap().code(), Some(3));

    Stage::until("the place is given back", || stage.sessions("loft") == 0);
    let (status, share) = stage.share("loft");
    assert_eq!((status, share["load"].as_u64()), (200, Some(10)));
}

#[test]
fn a_box_that_is_down_is_passed_over() {
    let mut stage = Stage::new("down");
    stage.work("loft", "loft");
    stage.load("den", 0);
    stage.load("loft", 400);
    assert_eq!(stage.taken(), "loft");
    // One that comes back is used again.
    stage.work("den", "den");
    assert_eq!(stage.taken(), "den");
    Stage::until("every place is given back", || {
        stage.sessions("den") == 0 && stage.sessions("loft") == 0
    });
}

#[test]
fn a_box_with_another_ones_secret_gets_no_session() {
    let mut stage = Stage::new("secret");
    stage.work("den", "attic");
    stage.load("den", 0);
    let output = stage.claude("echo ran > ran").output().unwrap();
    assert_eq!(output.status.code(), Some(69));
    let words = String::from_utf8(output.stderr).unwrap();
    assert!(words.contains("No box answered"), "{words}");
    assert!(!stage.on_edge("ran").exists());
    assert_eq!(stage.sessions("den"), 0);
    stage.work("loft", "loft");
    assert_eq!(stage.taken(), "loft");
}

/// It is paired, idle and has a worker with the right secret, but nobody
/// listed it.
#[test]
fn a_box_that_is_not_listed_gets_no_session() {
    let mut stage = Stage::new("unlisted");
    stage.work("attic", "attic");
    stage.load("attic", 0);
    let output = stage.claude("echo $box").output().unwrap();
    assert_eq!(output.status.code(), Some(69));
    assert_eq!(output.stdout, b"");
    assert_eq!(stage.share("attic"), (404, Value::Null));
}

#[test]
fn a_box_that_is_lost_in_the_middle_gives_its_place_back() {
    let mut stage = Stage::new("lost");
    stage.work("den", "den");
    let shim = stage.claude("kill -KILL $PPID; sleep 60").output().unwrap();
    assert_eq!(shim.status.code(), Some(69));
    let words = String::from_utf8(shim.stderr).unwrap();
    assert!(
        words.contains("the box this agent ran on is gone"),
        "{words}"
    );
    Stage::until("the place is given back", || stage.sessions("den") == 0);
    // The box itself is still one of T3 Code's.
    assert_eq!(stage.taken(), "den");
}
