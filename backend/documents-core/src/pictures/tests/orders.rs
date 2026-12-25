use std::format;
use std::string::ToString;

use serde_json::json;

use crate::pictures::{Age, By, Document, Limit, Outcome, Settings};

fn child(doc: &mut Document, name: &str) {
    let mut settings = Settings::default();
    settings.mark(Some(Age::Child), 1);
    doc.keep(name, settings);
}

#[test]
fn a_finished_purchase_marks_whoever_started_it() {
    let mut doc = Document::default();
    doc.order_started("ana", "one", 10);
    assert_eq!(doc.order_stage("one", "paying", 11), Outcome::Unchanged);
    let marked = Outcome::Marked("ana".to_string());
    assert_eq!(doc.order_stage("one", "done", 12), marked);
    let mark = doc.settings("ana").age().unwrap();
    assert_eq!(
        (mark.age(), mark.by(), mark.since()),
        (Age::Adult, By::Binance, 12)
    );
    // Asked again, the order is gone and nothing changes.
    assert_eq!(doc.order_stage("one", "done", 13), Outcome::Unchanged);
}

#[test]
fn coins_kept_on_binance_count_and_a_failed_order_does_not() {
    let mut doc = Document::default();
    doc.order_started("ana", "one", 10);
    doc.order_started("bo", "two", 10);
    let marked = Outcome::Marked("ana".to_string());
    assert_eq!(doc.order_stage("one", "kept", 11), marked);
    assert_eq!(doc.order_stage("two", "failed", 11), Outcome::Closed);
    assert!(doc.settings("bo").age().is_none());
    assert_eq!(doc.marks().len(), 1);
}

#[test]
fn a_purchase_never_overrules_an_administrators_child_mark() {
    let mut doc = Document::default();
    child(&mut doc, "tom");
    doc.order_started("tom", "one", 10);
    assert_eq!(doc.order_stage("one", "done", 11), Outcome::Closed);
    assert!(doc.settings("tom").is_child());
}

#[test]
fn an_old_order_is_dropped_when_the_next_one_starts() {
    let month = Limit::OrderAge.seconds();
    let mut doc = Document::default();
    doc.order_started("ana", "old", 10);
    doc.order_started("ana", "young", 11);
    doc.order_started("bo", "next", 10 + month);
    assert_eq!(
        doc.order_stage("old", "done", 10 + month),
        Outcome::Unchanged
    );
    let marked = Outcome::Marked("ana".to_string());
    assert_eq!(doc.order_stage("young", "done", 10 + month), marked);
}

#[test]
fn the_oldest_order_goes_when_too_many_wait() {
    let mut doc = Document::default();
    for at in 0..=Limit::Orders.seconds() {
        doc.order_started("ana", &format!("order-{at}"), at);
    }
    assert_eq!(
        doc.order_stage("order-0", "failed", 300),
        Outcome::Unchanged
    );
    assert_eq!(doc.order_stage("order-1", "failed", 300), Outcome::Closed);
}

#[test]
fn defaults_and_forgotten_people_leave_nothing() {
    let mut doc = Document::default();
    child(&mut doc, "tom");
    doc.order_started("tom", "one", 10);
    doc.keep("ana", Settings::default());
    assert!(!doc.forget("ana"));
    assert!(doc.forget("tom"));
    assert_eq!(
        serde_json::to_value(&doc).unwrap(),
        json!({"people": {}, "orders": {}})
    );
}

#[test]
fn the_file_on_disk_keeps_its_shape() {
    let written = json!({
        "people": {"ana": {
            "blur": "strangers",
            "trusted": ["@bo:box.local"],
            "nudityCheck": true,
            "detailsCheck": false,
            "age": {"age": "adult", "by": "admin", "since": 5},
        }},
        "orders": {"one": {"name": "ana", "at": 9}},
    });
    let doc: Document = serde_json::from_value(written.clone()).unwrap();
    assert_eq!(serde_json::to_value(&doc).unwrap(), written);
}
