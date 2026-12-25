use super::*;
use std::collections::BTreeSet;

#[test]
fn a_call_needs_a_real_room() {
    let mut calls = Book::on("b");
    let mut start = |room: &str| {
        let (id, eva) = (
            CallId::new("0".repeat(32)),
            UserId::parse("@eva:b").unwrap(),
        );
        calls.create(id, eva, room, BTreeSet::new(), true, Instant::now())
    };
    assert_eq!(start("#alias:b"), Err(Refusal::BadRoom));
    assert_eq!(start("!short"), Err(Refusal::BadRoom));
    assert!(start("!abc:mattbox.home.arpa").is_ok());
}
