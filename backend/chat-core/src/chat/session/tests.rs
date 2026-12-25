use super::super::scripted::Scripted;
use super::{json, ChatError, Session};

#[test]
fn a_device_name_is_one_short_line_and_a_device_id_what_a_server_makes() {
    assert_eq!(Session::clean_device_name(" Fire\r\nfox "), "Firefox");
    assert_eq!(Session::clean_device_name(&"x".repeat(90)).len(), 64);
    assert!(Session::valid_device_id("DEV_1-a"));
    assert!(!Session::valid_device_id(""));
    assert!(!Session::valid_device_id("../../x"));
    assert!(!Session::valid_device_id(&"D".repeat(33)));
}

#[test]
fn a_login_answer_for_someone_else_opens_nothing() {
    let hs = Scripted::always(json!({
        "user_id": "@matus:mattbox.local", "access_token": "tok", "device_id": "DEV1",
    }));
    let service = hs.service();
    let ok = service.session("matus", "@matus:mattbox.local", Some("DEV1"), Some("\n"));
    assert_eq!(ok.unwrap().device_id, "DEV1");
    let sent = hs.last();
    assert_eq!(sent.body()["device_id"], "DEV1");
    assert_eq!(sent.body()["initial_device_display_name"], "LosOS Chat");
    let wrong = service.session("eva", "@eva:mattbox.local", None, None);
    assert!(matches!(
        wrong,
        Err(ChatError::Homeserver { status: 200, .. })
    ));
    assert!(hs.last().body().get("device_id").is_none());
}
