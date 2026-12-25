use super::Number;
use serde_json::json;

#[test]
fn a_number_is_between_one_and_sixteen() {
    let name = |number| Number::new(number).map(Number::name);
    assert_eq!(name(1).as_deref(), Some("t3code-1"));
    assert_eq!(name(16).as_deref(), Some("t3code-16"));
    for bad in [0, 17, 256, 257, u64::MAX] {
        assert_eq!(name(bad), None, "{bad}");
    }
}

#[test]
fn a_label_is_a_number_written_one_way() {
    assert_eq!(Number::parse("3"), Number::new(3));
    for bad in ["", "03", "+3", " 3", "3/../x", "-1", "17"] {
        assert_eq!(Number::parse(bad), None, "{bad:?}");
    }
}

#[test]
fn a_body_names_one_whole_number() {
    assert_eq!(Number::from_body(&json!({ "number": 3 })), Number::new(3));
    for bad in [
        json!(null),
        json!({}),
        json!({ "number": "3" }),
        json!({ "number": 3.5 }),
        json!({ "number": -3 }),
        json!([3]),
    ] {
        assert_eq!(Number::from_body(&bad), None, "{bad}");
    }
}
