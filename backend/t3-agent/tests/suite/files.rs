//! The barrier: what the agent says is never ahead of what it did.

use std::fs;
use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::fs::PermissionsExt as _;

use super::stage::Stage;

#[test]
fn a_change_is_there_before_the_words_behind_it() {
    let stage = Stage::new();
    let script = "while read n; do echo \"$n\" > small; mkdir -p d$n; echo $n > d$n/f; \
        head -c 300000 /dev/zero | tr '\\0' \"$n\" > big; echo done; done";
    let mut shim = stage.claude(script).spawn().unwrap();
    let mut input = shim.stdin.take().unwrap();
    let mut output = BufReader::new(shim.stdout.take().unwrap());
    for round in 0..10_u8 {
        writeln!(input, "{round}").unwrap();
        let mut line = String::new();
        output.read_line(&mut line).unwrap();
        assert_eq!(line, "done\n");
        // No waiting here: this is what T3 Code's diff would see.
        let small = fs::read_to_string(stage.on_edge("small")).unwrap();
        assert_eq!(small, format!("{round}\n"));
        let deep = stage.on_edge(&format!("d{round}/f"));
        assert_eq!(fs::read_to_string(deep).unwrap(), format!("{round}\n"));
        let big = fs::read(stage.on_edge("big")).unwrap();
        assert_eq!(big, vec![b'0' + round; 300_000]);
    }
    drop(input);
    assert!(shim.wait().unwrap().success());
}

#[test]
fn input_is_never_ahead_of_the_edges_changes() {
    let stage = Stage::new();
    fs::write(stage.on_edge("tool"), "#!/bin/sh\necho first\n").unwrap();
    let mode = fs::Permissions::from_mode(0o755);
    fs::set_permissions(stage.on_edge("tool"), mode).unwrap();
    let script = "while read n; do ./tool; cat note; done";
    let mut shim = stage.claude(script).spawn().unwrap();
    let mut input = shim.stdin.take().unwrap();
    let mut output = BufReader::new(shim.stdout.take().unwrap());
    for round in 0..30 {
        fs::write(stage.on_edge("note"), format!("note {round}\n")).unwrap();
        writeln!(input, "go").unwrap();
        let mut lines = [String::new(), String::new()];
        for line in &mut lines {
            output.read_line(line).unwrap();
        }
        assert_eq!(lines, ["first\n".into(), format!("note {round}\n")]);
    }
    drop(input);
    assert!(shim.wait().unwrap().success());
}

#[test]
fn deletions_go_both_ways() {
    let stage = Stage::new();
    fs::create_dir(stage.on_edge("folder")).unwrap();
    for name in ["folder/one", "two", "three"] {
        fs::write(stage.on_edge(name), "1").unwrap();
    }
    let script = "rm -r folder two; echo gone; read n; ls";
    let mut shim = stage.claude(script).spawn().unwrap();
    let mut output = BufReader::new(shim.stdout.take().unwrap());
    let mut line = String::new();
    output.read_line(&mut line).unwrap();
    assert!(!stage.on_edge("folder").exists());
    assert!(!stage.on_edge("two").exists());
    fs::remove_file(stage.on_edge("three")).unwrap();
    fs::write(stage.on_edge("four"), "1").unwrap();
    writeln!(shim.stdin.take().unwrap(), "go").unwrap();
    line.clear();
    output.read_line(&mut line).unwrap();
    assert_eq!(line, "four\n");
    assert!(shim.wait().unwrap().success());
}

#[test]
fn what_was_written_at_the_very_end_is_there() {
    let stage = Stage::new();
    for round in 0..10 {
        // Nothing is said, and the last writer is a child left behind.
        let script = format!("(sleep 0.05; echo {round} > late) & echo {round} > last");
        let mut shim = stage.claude(&script);
        assert!(shim.status().unwrap().success());
        let last = fs::read_to_string(stage.on_edge("last")).unwrap();
        assert_eq!(last, format!("{round}\n"));
        let late = fs::read(stage.on_worker("late")).ok();
        assert_eq!(fs::read(stage.on_edge("late")).ok(), late);
    }
}

#[test]
fn both_ends_come_to_rest() {
    let stage = Stage::new();
    let script = "echo 1 > made; echo made; read n; stat -c '%i %z' made given; echo end";
    let mut shim = stage.claude(script).spawn().unwrap();
    let mut output = BufReader::new(shim.stdout.take().unwrap());
    output.read_line(&mut String::new()).unwrap();
    fs::write(stage.on_edge("given"), "2").unwrap();
    Stage::until("the change arrives without any input", || {
        fs::read(stage.on_worker("given")).is_ok()
    });
    let changed = || {
        ["made", "given"].map(|name| {
            use std::os::unix::fs::MetadataExt as _;
            let [edge, worker] = [stage.on_edge(name), stage.on_worker(name)]
                .map(|path| fs::metadata(path).unwrap())
                .map(|found| (found.ino(), found.ctime(), found.ctime_nsec()));
            (edge, worker)
        })
    };
    let before = changed();
    std::thread::sleep(std::time::Duration::from_millis(700));
    // Written once each, and never again by an echo.
    assert_eq!(changed(), before);
    drop(shim.stdin.take());
    assert!(shim.wait().unwrap().success());
}
