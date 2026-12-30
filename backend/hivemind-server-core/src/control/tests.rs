use alloc::format;
use alloc::string::String;
use alloc::vec;

use super::Command;

#[test]
fn lines_become_commands() {
    assert_eq!(Command::parse("pair-show\n"), Ok(Command::PairShow));
    assert_eq!(Command::parse("peers\n"), Ok(Command::Peers));
    let key = "00".repeat(32);
    let Ok(Command::Read { session }) = Command::parse(&format!("read\tab12\t{key}\ta/b.md"))
    else {
        panic!("read")
    };
    assert_eq!(session.path, ["a", "b.md"]);
    assert_eq!(
        Command::parse("push\tab12\tb.local,c.local"),
        Ok(Command::Push {
            person: "ab12".into(),
            to: vec!["b.local".into(), "c.local".into()]
        })
    );
}

#[test]
fn bad_lines_are_refused() {
    let key = "00".repeat(32);
    assert!(Command::parse(&format!("read\t../x\t{key}\ta")).is_err());
    assert!(Command::parse(&format!("read\tab\t{key}\t../etc")).is_err());
    assert!(Command::parse("read\tab\tzz\ta").is_err());
    assert!(Command::parse("rm\t-rf").is_err());
    assert!(Command::parse(&format!("list\tab\t{key}\t../x")).is_err());
    let Ok(Command::List { session }) = Command::parse(&format!("list\tab\t{key}\t/")) else {
        panic!("list")
    };
    assert_eq!(session.path, [] as [String; 0]);
}

#[test]
fn a_word_and_its_topic_are_read() {
    assert_eq!(
        Command::parse("say\tab12\tbeef"),
        Ok(Command::Say {
            topic: "ab12".into(),
            body: vec![0xbe, 0xef],
        })
    );
    assert!(Command::parse("say\tnot hex\tbeef").is_err());
    assert!(Command::parse("hear\t../x").is_err());
}
