use super::*;
use serde_json::json;

/// What one box offers: `chat.enable` at `chat`, its name, and one more.
fn offered(chat: Option<&str>) -> Vec<Value> {
    vec![
        json!({ "name": "chat.enable", "set": chat, "managed": true }),
        json!({ "name": "hostName", "set": "\"box\"", "managed": true, "perBox": true }),
        json!({ "name": "cloud.trashDays", "set": null, "managed": true }),
    ]
}

fn change(set: &Value, clear: &[&str]) -> Change {
    serde_json::from_value(json!({ "set": set, "clear": clear })).unwrap()
}

#[test]
fn a_new_gateway_changes_nothing_on_a_box_that_joins() {
    let none = Settings::default();
    assert!(none.behind("reception", &offered(Some("true"))).is_empty());
}

#[test]
fn a_shared_value_reaches_every_box_that_differs() {
    let known = offered(None);
    let mut settings = Settings::default();
    settings
        .change(
            None,
            change(&json!({ "chat.enable": "false" }), &[]),
            &known,
        )
        .unwrap();
    let behind = settings.behind("reception", &offered(Some("true")));
    assert_eq!(Value::Object(behind), json!({ "chat.enable": "false" }));
    assert!(settings
        .behind("reception", &offered(Some("false")))
        .is_empty());

    // Back to the default is a value of its own.
    settings
        .change(None, change(&json!({ "chat.enable": null }), &[]), &known)
        .unwrap();
    let behind = settings.behind("reception", &offered(Some("true")));
    assert_eq!(Value::Object(behind), json!({ "chat.enable": null }));

    // No longer decided, each box keeps what it has.
    settings
        .change(None, change(&json!({}), &["chat.enable"]), &known)
        .unwrap();
    assert_eq!(settings, Settings::default());
}

#[test]
fn a_box_can_have_a_value_of_its_own() {
    let known = offered(None);
    let mut settings = Settings::default();
    settings
        .change(
            None,
            change(&json!({ "chat.enable": "false" }), &[]),
            &known,
        )
        .unwrap();
    let own = change(
        &json!({ "chat.enable": "true", "hostName": "\"lab\"" }),
        &[],
    );
    settings.change(Some("lab"), own, &known).unwrap();
    assert!(settings.has_own("lab"));
    let behind = settings.behind("lab", &offered(Some("true")));
    assert_eq!(Value::Object(behind), json!({ "hostName": "\"lab\"" }));
    let rows = settings.own_rows("lab", &known);
    assert_eq!(rows[0]["decided"], true);
    assert_eq!(rows[2]["decided"], false);
    assert_eq!(
        settings.wanted("reception", "chat.enable"),
        Some(&Some("false".to_string()))
    );
}

#[test]
fn an_option_an_older_box_lacks_is_not_sent_to_it() {
    let mut settings = Settings::default();
    let own = change(&json!({ "cloud.trashDays": "30" }), &[]);
    settings.change(None, own, &offered(None)).unwrap();
    assert!(settings.behind("old", &offered(None)[..2]).is_empty());
}

#[test]
fn a_change_no_box_could_take_is_refused_whole() {
    let known = offered(None);
    let mut settings = Settings::default();
    for set in [
        json!({}),
        json!({ "upgradeFlakeUri": "\"x\"" }),
        json!({ "hostName": "\"same\"" }),
        json!({ "chat.enable": "true\n}" }),
        json!({ "chat.enable": "true", "nope": "1" }),
    ] {
        assert!(settings.change(None, change(&set, &[]), &known).is_err());
    }
    assert_eq!(settings, Settings::default());
}

#[test]
fn the_page_sees_where_the_boxes_do_not_agree() {
    let (on, off) = (offered(Some("true")), offered(Some("false")));
    let mut settings = Settings::default();
    let rows = settings.shared_rows(&[&on, &off]);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0]["mixed"], true);
    assert_eq!(rows[0]["set"], Value::Null);
    assert_eq!(rows[1]["mixed"], false);
    assert_eq!(rows[1]["set"], "\"box\"");

    let decide = change(&json!({ "chat.enable": "true" }), &[]);
    settings.change(None, decide, &on).unwrap();
    let rows = settings.shared_rows(&[&on, &off]);
    assert_eq!(rows[0]["mixed"], false);
    assert_eq!(rows[0]["decided"], true);
    assert_eq!(rows[0]["set"], "true");
}
