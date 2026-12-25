use super::ToolOutput;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

#[test]
fn a_report_carries_the_end_of_a_long_log() {
    let log: Vec<String> = (1..=310).map(|line| format!("line {line}")).collect();
    let tail = ToolOutput::tail(log.join("\n").as_bytes());
    assert_eq!(tail.len(), 300);
    assert_eq!(tail[0], "line 11");
    assert_eq!(tail[299], "line 310");
    assert_eq!(ToolOutput::tail(b"one\n"), ["one"]);
}

#[test]
fn journal_lines_survive_bytes_that_are_not_text() {
    assert_eq!(ToolOutput::journal(b"a\n\xff\n"), ["a", "\u{fffd}"]);
}
