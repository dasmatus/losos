use super::{LogFollow, LogNews};
use crate::watch::measure::Unit;
use crate::watch::Measure;

#[test]
fn a_line_waits_for_its_end() {
    let mut follow = LogFollow::default();
    assert_eq!(follow.read_from(0), None);
    assert_eq!(follow.read_from(7), Some(0));
    assert_eq!(follow.take(b"one\r\ntw").lines, ["one"]);
    assert_eq!(follow.read_from(7), None);
    assert_eq!(follow.read_from(9), Some(7));
    assert_eq!(follow.take(b"o\n").lines, ["two"]);
    assert_eq!(follow.take(b""), LogNews::default());
}

#[test]
fn a_log_that_shrank_is_read_from_its_start() {
    let mut follow = LogFollow::default();
    follow.take(b"half a line");
    assert_eq!(follow.read_from(4), Some(0));
    assert_eq!(follow.take(b"new\n").lines, ["new"]);
}

#[test]
fn progress_is_told_before_its_line_ends_and_old_draws_go() {
    let mut follow = LogFollow::default();
    let news = follow
        .take(b"\rReceiving objects:  1% (1/266)\rReceiving objects:  45% (120/266), 1.2 MiB");
    assert_eq!(
        news.measure,
        Some(Measure {
            unit: Unit::Objects,
            done: 120,
            total: 266,
        })
    );
    assert_eq!(news.lines, [""; 0]);
    assert_eq!(
        follow.pending,
        b"\rReceiving objects:  45% (120/266), 1.2 MiB"
    );
}
