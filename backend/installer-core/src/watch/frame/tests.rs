use super::Frame;
use crate::watch::measure::Unit;
use crate::watch::{Board, LogEntry, Measure, WatchEvent};
use alloc::borrow::ToOwned;
use alloc::vec::Vec;
use core::time::Duration;

#[test]
fn a_change_is_named_by_its_kind() {
    let log = WatchEvent::Log(
        LogEntry::build()
            .seq(1)
            .elapsed_secs(2)
            .line("hello\nthere".to_owned())
            .done(),
    );
    assert_eq!(
        Frame::change(&log).as_deref(),
        Some("event: log\ndata: {\"seq\":1,\"elapsedSecs\":2,\"line\":\"hello\\nthere\"}\n\n")
    );
    let measure = WatchEvent::Measure(Measure::new(Unit::Objects, 1, 3));
    assert_eq!(
        Frame::change(&measure).as_deref(),
        Some("event: measure\ndata: {\"unit\":\"objects\",\"done\":1,\"total\":3}\n\n")
    );
}

#[test]
fn the_whole_state_opens_a_stream_and_follows_as_a_status() {
    let snapshot = Board::new("box".to_owned(), Vec::new()).snapshot(Duration::ZERO);
    let opening = Frame::opening(&snapshot).unwrap();
    assert!(opening.starts_with("event: snapshot\ndata: {\"status\":\"running\""));
    assert!(opening.contains("\"hostName\":\"box\""));
    assert!(opening.ends_with("}\n\n"));
    let status = Frame::change(&WatchEvent::Status(snapshot)).unwrap();
    assert!(status.starts_with("event: status\ndata: {\"status\":\"running\""));
}
