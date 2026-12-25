use super::*;
use alloc::vec;

fn said(id: &str, room: &str, name: &str, text: &str) -> CacheEvent {
    CacheEvent {
        id: id.into(),
        room: room.into(),
        sender: format!("@{name}:box.local"),
        sender_name: name.into(),
        text: text.into(),
    }
}

#[test]
fn a_message_two_assistants_hear_is_kept_once() {
    let mut ring = Ring::default();
    ring.remember(said("$1", "!a", "eva", "hello"));
    ring.remember(said("$1", "!a", "eva", "hello"));
    assert_eq!(ring.room("!a", 9).count(), 1);
}

#[test]
fn a_room_is_read_in_the_order_it_was_said_and_alone() {
    let mut ring = Ring::default();
    ring.remember(said("$1", "!a", "eva", "the freeze is on Friday"));
    ring.remember(said("$2", "!b", "eva", "elsewhere"));
    ring.remember(said("$3", "!a", "Scribe", "noted"));
    assert_eq!(
        ring.talk("!a", Speakers::All),
        "eva: the freeze is on Friday\nScribe: noted"
    );
    assert_eq!(ring.talk("!c", Speakers::All), "");
}

#[test]
fn a_long_room_gives_its_newest_messages() {
    let mut ring = Ring::default();
    for number in 0..10 {
        ring.remember(said(&format!("${number}"), "!a", "eva", &"x".repeat(900)));
    }
    ring.remember(said("$last", "!a", "eva", "the newest"));
    let talk = ring.talk("!a", Speakers::All);
    assert!(talk.ends_with("the newest"));
    assert!(talk.chars().count() <= Bound::TalkChars as usize + 10);
}

#[test]
fn a_full_ring_lets_the_oldest_go() {
    let mut ring = Ring::default();
    for number in 0..=Bound::Events as usize {
        ring.remember(said(&format!("${number}"), "!a", "eva", "x"));
    }
    assert_eq!(ring.events.len(), Bound::Events as usize);
    assert_eq!(ring.events[0].id, "$1");
}

#[test]
fn a_search_reads_every_room_in_any_case() {
    let mut ring = Ring::default();
    ring.remember(said("$1", "!a", "eva", "The Ferry is late"));
    ring.remember(said("$2", "!b", "eva", "a ferry"));
    ring.remember(said("$3", "!b", "eva", "a train"));
    let found = ring.find(&["FERRY".into()], 9, |text| vec![text.into()]);
    assert_eq!(
        found,
        [
            ("!b".into(), vec!["a ferry".into()]),
            ("!a".into(), vec!["The Ferry is late".into()]),
        ] as [(String, Vec<String>); 2]
    );
    assert_eq!(ring.find(&["ferry".into()], 1, |_| vec![]).len(), 1);
}
