use std::prelude::v1::*;

use crate::{Answer, Ask, Broken, Candidate, Choice, Limit};

struct Order;

impl Order {
    fn of(key: &str, boxes: &[Candidate]) -> Vec<std::string::String> {
        Choice::of(key, boxes).each().map(Into::into).collect()
    }
}

#[test]
fn the_least_busy_box_is_first() {
    let boxes = [
        Candidate::new("busy").load(80, 5),
        Candidate::new("calm").load(10, 5),
        Candidate::new("middle").load(40, 5),
    ];
    assert_eq!(Order::of("k", &boxes), ["calm", "middle", "busy"]);
    assert_eq!(Choice::of("k", &boxes).first(), Some("calm"));
    assert_eq!(Choice::of("k", &[]).first(), None);
}

#[test]
fn an_open_session_counts_a_quarter_of_a_core() {
    let boxes = [
        Candidate::new("one").load(10, 0).session("x"),
        Candidate::new("two").load(34, 0),
        Candidate::new("three").load(36, 0),
    ];
    assert_eq!(Order::of("k", &boxes), ["two", "one", "three"]);
}

#[test]
fn a_key_stays_on_its_box_however_busy() {
    let boxes = [
        Candidate::new("calm").load(0, 0),
        Candidate::new("home").load(400, 300).session("k"),
    ];
    assert_eq!(Order::of("k", &boxes), ["home", "calm"]);
}

#[test]
fn the_empty_key_belongs_to_nobody() {
    let boxes = [
        Candidate::new("calm").load(0, 0),
        Candidate::new("full").load(0, 0).session(""),
    ];
    assert_eq!(Order::of("", &boxes), ["calm", "full"]);
}

#[test]
fn an_old_load_counts_as_unknown_and_goes_last() {
    let boxes = [
        Candidate::new("silent"),
        Candidate::new("stale").load(0, 91),
        Candidate::new("fresh").load(300, 90),
    ];
    assert_eq!(Order::of("k", &boxes), ["fresh", "silent", "stale"]);
}

#[test]
fn the_doors_lines_read_back() {
    let ask = Ask::new("/home/coder/a \"b\" claude");
    assert!(ask.line().ends_with('\n'));
    assert_eq!(Ask::read(ask.line().as_bytes()), Ok(ask));
    assert_eq!(Answer::Box("b1".into()).line(), "{\"box\":\"b1\"}\n");
    let error = Answer::Error("no box answers".into());
    assert_eq!(error.line(), "{\"error\":\"no box answers\"}\n");
    assert_eq!(Answer::read(error.line().as_bytes()), Ok(error));
    assert_eq!(Ask::read(b"{\"key\":1}"), Err(Broken::Unreadable));
    let long = std::vec![b' '; Limit::Line.bytes() + 1];
    assert_eq!(Ask::read(&long), Err(Broken::TooLong));
}
