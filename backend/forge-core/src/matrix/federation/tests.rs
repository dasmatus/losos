use super::*;
use serde_json::json;

#[test]
fn the_api_is_at_a_named_port_a_delegated_server_or_8448() {
    let named = Federation::named("box.local:4443");
    assert_eq!(named.as_deref(), Some("https://box.local:4443"));
    assert_eq!(Federation::named("box.local"), None);
    let found =
        |status, to: &str| Federation::found("box.local", Some(&(status, json!({"m.server": to}))));
    assert_eq!(found(200, "chat.box.local"), "https://chat.box.local:8448");
    assert_eq!(
        found(200, "chat.box.local:443"),
        "https://chat.box.local:443"
    );
    assert_eq!(found(200, "chat box/x"), "https://box.local:8448");
    assert_eq!(found(404, "chat.box.local"), "https://box.local:8448");
    assert_eq!(
        Federation::found("box.local", None),
        "https://box.local:8448"
    );
    assert_eq!(
        Federation::whose("https://box.local:8448", "a b"),
        "https://box.local:8448/_matrix/federation/v1/openid/userinfo?access_token=a%20b"
    );
}

#[test]
fn a_server_vouches_only_for_its_own_people() {
    let says =
        |status, sub: &str| Federation::vouched("kitchenbox.local", status, &json!({ "sub": sub }));
    let eva = "@eva:kitchenbox.local";
    assert_eq!(says(200, eva), Ok(Some(eva.into())));
    assert_eq!(says(401, eva), Ok(None));
    assert_eq!(says(200, "@eva:mattbox.local"), Ok(None));
    assert_eq!(says(200, "eva"), Ok(None));
    assert_eq!(
        Federation::vouched("kitchenbox.local", 200, &Value::Null),
        Err(AskError::Garbled("kitchenbox.local".into()))
    );
}
