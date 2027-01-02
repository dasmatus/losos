//! The Hive section's reads and pairing, as the hive plugin makes them:
//! `losos-hivemind ask` against a running service's control socket.

use std::process::ExitCode;

use losos_hivemind_server::ask::Ask;

mod common;
use common::Running;

struct Words;

impl Words {
    fn of(words: &[&str]) -> Vec<String> {
        std::iter::once("losos-hivemind")
            .chain(words.iter().copied())
            .map(String::from)
            .collect()
    }
}

#[tokio::test]
async fn peers_lists_each_paired_box_with_its_address_and_key() {
    let dir = tempfile::tempdir().expect("dir");
    let home = Running::start(dir.path(), "home.local").await;
    assert_eq!(home.ask("peers").await, "ok", "nobody paired yet");
    let b = Running::start(dir.path(), "b.local").await;
    let a = Running::start(dir.path(), "a.local").await;
    assert_eq!(b.pair(&home).await, "ok\tb.local");
    assert_eq!(a.pair(&home).await, "ok\ta.local");
    let answer = home.ask("peers").await;
    let words: Vec<&str> = answer.split('\t').collect();
    assert_eq!(words.len(), 7, "{answer}");
    assert_eq!((words[1], words[2]), ("a.local", a.url().as_str()));
    assert_eq!((words[4], words[5]), ("b.local", b.url().as_str()));
    for key in [words[3], words[6]] {
        assert_eq!(key.len(), 64);
        assert!(key.bytes().all(|c| c.is_ascii_hexdigit()));
    }
    assert_ne!(words[3], words[6]);
    let written = std::fs::read_dir(home.objects()).map_or(0, Iterator::count);
    assert_eq!(written, 0, "listing and pairing write no objects");
}

#[tokio::test]
async fn ask_sends_one_line_and_exits_by_the_answer() {
    let dir = tempfile::tempdir().expect("dir");
    let home = Running::start(dir.path(), "home.local").await;
    let control = home.control().to_string_lossy().into_owned();
    let run = move |words: Vec<String>| {
        let control = control.clone();
        tokio::task::spawn_blocking(move || {
            Ask::from_args(&words).map(|ask| ask.run(&control) == ExitCode::SUCCESS)
        })
    };
    assert_eq!(
        run(Words::of(&["ask", "peers"])).await.expect("join"),
        Some(true)
    );
    assert_eq!(
        run(Words::of(&["ask", "no-such"])).await.expect("join"),
        Some(false)
    );
    assert_eq!(run(Words::of(&["serve"])).await.expect("join"), None);
    let tab = Ask::from_args(&Words::of(&["ask", "read\tx"])).expect("asked");
    assert_eq!(tab.line(), None, "a tab would split the word");
    let empty = Ask::from_args(&Words::of(&["ask"])).expect("asked");
    assert_eq!(empty.line(), None);
    let bare = Ask::from_args(&Words::of(&["ask", "pair-show"])).expect("asked");
    assert_eq!(bare.line().as_deref(), Some("pair-show\n"));
}

#[test]
fn a_lone_dash_reads_the_words_from_stdin() {
    let line = |args: &[&str], input: &str| {
        Ask::from_args(&Words::of(args))
            .expect("asked")
            .or_from(input.as_bytes())
            .line()
    };
    let typed = "pair-type\tws://home.local:2334\tabcdabcdabcdabcdabcd\n";
    assert_eq!(line(&["ask", "-"], typed).as_deref(), Some(typed));
    assert_eq!(line(&["ask", "peers"], typed).as_deref(), Some("peers\n"));
    assert_eq!(line(&["ask", "-"], ""), None);
    assert_eq!(line(&["ask", "-"], "\n"), None);
    assert_eq!(line(&["ask", "-"], "pair-type\tws://home"), None, "cut off");
    assert_eq!(line(&["ask", "-"], "pair-show\r\n"), None);
    let long = "x".repeat(512 * 1024);
    assert_eq!(line(&["ask", "-"], &format!("{long}\n")), None);
}
