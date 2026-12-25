use super::*;
use crate::tests::fake::Fake;
use alloc::vec;

#[test]
fn the_session_is_read_off_the_cookie() {
    let cookies = vec![
        "other=1; Path=/".to_string(),
        "losos_session=abc123; Domain=box.local; Path=/; Secure; HttpOnly; SameSite=Lax"
            .to_string(),
    ];
    assert_eq!(session_of(&cookies).as_deref(), Some("abc123"));
    assert_eq!(session_of(&["losos_session=; Max-Age=0".to_string()]), None);
}

#[test]
fn keys_have_one_shape() {
    assert!(well_formed(&"a".repeat(64)));
    assert!(!well_formed(&"g".repeat(64)));
    assert!(!well_formed("abc"));
}

/// Where Matus's right password leads when `user/info` answers `status`
/// with `data`, and None when the page says LosOS Login does not answer.
fn led_to(status: u16, data: &serde_json::Value) -> Option<String> {
    let mut fake = Fake::owner();
    let answer = |status, json, cookies| {
        LoginAnswer::build()
            .status(status)
            .json(json)
            .cookies(cookies)
            .done()
    };
    let cookie = vec!["losos_session=s1; Path=/".to_string()];
    let none = serde_json::Value::Null;
    fake.login_mut()
        .insert("firstfactor".into(), answer(200, none.clone(), cookie));
    fake.login_mut()
        .insert("authz/auth-request".into(), answer(401, none, vec![]));
    fake.login_mut().insert(
        "user/info".into(),
        answer(status, json!({ "data": data }), vec![]),
    );
    let form = [("username", "matus"), ("password", "pw")]
        .map(|(name, value)| (name.to_string(), value.to_string()));
    let m = Messages::from_pairs(losos_page::i18n::Locale::En, &[]);
    match Steps::password(&mut fake, &Forwarded::default(), &m, &form) {
        Outcome::Go(to) => to
            .headers
            .into_iter()
            .find_map(|(name, value)| (name == "location").then_some(value)),
        Outcome::Again(..) | Outcome::Down => None,
    }
}

#[test]
fn the_second_step_is_the_one_the_person_has() {
    let app = led_to(200, &json!({ "has_totp": true })).expect("a page");
    assert!(app.contains("step=code"), "{app}");
    let key = led_to(200, &json!({ "has_totp": false })).expect("a page");
    assert!(key.contains("step=passkey"), "{key}");
}

#[test]
fn an_unknown_second_step_is_not_taken_for_a_passkey() {
    assert_eq!(led_to(500, &serde_json::Value::Null), None);
}
