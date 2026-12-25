use super::Record;

#[test]
fn a_seed_is_cloned_then_waits_then_is_given() {
    let mut record = Record::fresh("/up");
    assert_eq!((record.sync(), &*record.name), ("missing", "losos"));
    record.landed();
    record.wait();
    assert_eq!((record.sync(), record.given_to()), ("waiting", None));
    record.give("eva");
    assert_eq!((record.sync(), record.given_to()), ("ready", Some("eva")));
    record.error = Some("no network".into());
    assert_eq!(record.sync(), "failed");
}

#[test]
fn an_older_record_still_opens() {
    let record: Record = serde_json::from_str(r#"{"url":"/up","name":"losos"}"#).unwrap();
    assert_eq!(record, Record::fresh("/up"));
}
