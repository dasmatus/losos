use super::*;
use serde_json::json;

#[test]
fn the_box_and_its_people_are_taken_out() {
    let answer = json!({ "people": [{ "name": "eva" }] });
    let names = PrivateNames::from_answers("mattbox\n", Some((200, &answer)));
    assert_eq!(
        names,
        Ok(PrivateNames(vec!["mattbox".into(), "eva".into()]))
    );
    let alone = json!({ "standalone": false, "people": [] });
    assert!(PrivateNames::from_answers("mattbox", Some((200, &alone))).is_ok());
}

#[test]
fn no_report_without_the_names_to_take_out() {
    let answer = json!({ "people": [{ "name": "eva" }] });
    for (host_name, people) in [
        ("mattbox", None),
        ("mattbox", Some((403, &answer))),
        ("mattbox", Some((500, &json!({ "error": "x" })))),
        ("mattbox", Some((200, &Value::Null))),
        ("\n", Some((200, &answer))),
    ] {
        assert_eq!(
            PrivateNames::from_answers(host_name, people),
            Err(Unknown),
            "{people:?}"
        );
    }
}
