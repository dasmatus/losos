use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::{opts, tenant};
use crate::t3code::boxes::Boxes;

fn boxes() -> Arc<Boxes> {
    let boxes = Boxes::new(&opts("/nowhere".into(), &["one", "two"], 26000));
    let mut live = [tenant("one", "token-one"), tenant("two", "token-two")];
    boxes.assign(&mut live);
    Arc::new(boxes)
}

fn share(boxes: &Boxes, id: &str, now: Instant) -> Value {
    serde_json::to_value(boxes.share(id, now)).expect("json")
}

#[test]
fn only_a_listed_box_gets_a_service_and_its_port_is_its_own() {
    let boxes = Boxes::new(&opts("/nowhere".into(), &["one", "two"], 26000));
    let mut live = [tenant("other", "x"), tenant("two", "x"), tenant("one", "x")];
    boxes.assign(&mut live);
    assert_eq!(*live[0].rented(), []);
    assert_eq!(*live[1].rented(), [("two:t3code".to_string(), 26001)]);
    assert_eq!(*live[2].rented(), [("one:t3code".to_string(), 26000)]);
    assert!(boxes.share("other", Instant::now()).is_none());
}

#[test]
fn a_load_counts_for_ninety_seconds() {
    let boxes = boxes();
    let start = Instant::now();
    let at = |seconds| start + Duration::from_secs(seconds);
    boxes.note("one", Some(10), start);
    boxes.note("two", Some(300), at(60));
    let first = |now| {
        boxes
            .take("key", &[], now)
            .expect("a place")
            .host()
            .to_string()
    };
    assert_eq!(first(at(90)), "one");
    assert_eq!(
        share(&boxes, "one", at(90)),
        json!({ "load": 10, "loadAgeSeconds": 90, "sessions": 0 })
    );
    // Its figure is too old now, so the busy box with a fresh one is first.
    assert_eq!(first(at(91)), "two");
    let old = json!({ "load": null, "loadAgeSeconds": null, "sessions": 0 });
    assert_eq!(share(&boxes, "one", at(91)), old);
}

#[test]
fn a_box_that_cannot_tell_its_load_and_one_not_listed_are_not_kept() {
    let boxes = boxes();
    let now = Instant::now();
    boxes.note("one", Some(10), now);
    boxes.note("one", None, now);
    boxes.note("other", Some(1), now);
    assert_eq!(share(&boxes, "one", now)["load"], Value::Null);
    assert_eq!(share(&boxes, "other", now), Value::Null);
}

#[test]
fn a_key_keeps_its_box_while_open_and_its_place_is_given_up_after() {
    let boxes = boxes();
    let now = Instant::now();
    boxes.note("one", Some(10), now);
    boxes.note("two", Some(20), now);
    let take = |key: &str, tried: &[String]| boxes.take(key, tried, now).expect("a place");
    let first = take("site codex", &[]);
    assert_eq!(first.host(), "one");
    // 10 + 25 is more than 20, and the same key still goes to its box.
    let other = take("site claude", &[]);
    assert_eq!(other.host(), "two");
    let again = take("site codex", &[]);
    assert_eq!(again.host(), "one");
    assert_eq!(share(&boxes, "one", now)["sessions"], 2);
    // Its box did not answer: the next one.
    assert_eq!(take("site codex", &["one".to_string()]).host(), "two");

    drop((first, again));
    assert_eq!(share(&boxes, "one", now)["sessions"], 0);
    drop(other);
    assert_eq!(take("site claude", &[]).host(), "one");
}

#[test]
fn a_box_that_went_away_is_not_chosen() {
    let boxes = boxes();
    let now = Instant::now();
    boxes.note("one", Some(0), now);
    boxes.assign(&mut [tenant("two", "token-two")]);
    assert_eq!(boxes.take("key", &[], now).expect("a place").host(), "two");
    boxes.assign(&mut []);
    assert!(boxes.take("key", &[], now).is_none());
    assert!(!boxes.has_links());
}

#[test]
fn the_empty_key_shares_a_box_with_nobody() {
    let boxes = boxes();
    let now = Instant::now();
    boxes.note("one", Some(10), now);
    boxes.note("two", Some(20), now);
    let first = boxes.take("", &[], now).expect("a place");
    assert_eq!(first.host(), "one");
    assert_eq!(boxes.take("", &[], now).expect("a place").host(), "two");
}

/// Its worker's secret would be one everybody can work out.
#[test]
fn a_box_with_an_empty_token_is_no_box() {
    let boxes = Boxes::new(&opts("/nowhere".into(), &["one", "two"], 26000));
    let mut live = [tenant("one", " \n"), tenant("two", "token-two\n")];
    boxes.assign(&mut live);
    assert_eq!(*live[0].rented(), []);
    let boxes = Arc::new(boxes);
    let place = boxes.take("key", &[], Instant::now()).expect("a place");
    assert_eq!(place.host(), "two");
    let tried = ["two".to_string()];
    assert!(boxes.take("key", &tried, Instant::now()).is_none());
}

#[test]
fn a_box_whose_load_is_not_known_is_tried_last_and_not_left_out() {
    let boxes = boxes();
    let now = Instant::now();
    boxes.note("two", Some(900), now);
    let place = boxes.take("key", &[], now).expect("a place");
    assert_eq!(place.host(), "two");
    let tried = ["two".to_string()];
    let place = boxes.take("key", &tried, now).expect("a place");
    assert_eq!(place.host(), "one");
}
