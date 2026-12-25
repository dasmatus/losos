//! Tests of signing a page's device in, and of who gets no chat.

use super::*;

#[test]
fn an_openid_token_names_the_person_and_a_held_person_gets_none() {
    let r = rig();
    let t = r.chat.openid(&person("eva", "Eva", &[])).unwrap();
    assert_eq!(t["access_token"], "openid-@eva:mattbox.local");
    assert_eq!(t["matrix_server_name"], Known::Server.text());
    assert_eq!(t["user_id"], "@eva:mattbox.local");
    assert_eq!(t["display_name"], "Eva");
    assert!(matches!(
        r.chat.openid(&person("held", "", &[crate::people::LOCKED])),
        Err(ChatError::NotForYou(_))
    ));
    assert!(matches!(
        Chat::off().openid(&person("eva", "", &[])),
        Err(ChatError::Off)
    ));
}

#[test]
fn a_first_session_makes_the_account_names_it_and_signs_a_device_in() {
    let r = rig();
    let s = r
        .chat
        .session(
            &person("matus", "Matúš", &["losos-admins"]),
            None,
            Some("Firefox"),
        )
        .unwrap();
    assert_eq!(*s.user_id(), "@matus:mattbox.local");
    assert!(s.access_token().starts_with("tok"));
    let state = r.hs.state().lock().unwrap();
    assert_eq!(state.accounts()["matus"], "Matúš");
    assert!(state.calls().iter().any(|c| c.starts_with(
        "PUT /_matrix/client/v3/profile/%40matus%3Amattbox.local/displayname?user_id="
    )));
}

#[test]
fn a_second_session_keeps_the_account_and_the_device_it_names() {
    let r = rig();
    let p = person("matus", "Matúš", &[]);
    let first = r.chat.session(&p, None, None).unwrap();
    let again = r.chat.session(&p, Some(first.device_id()), None).unwrap();
    assert_eq!(*again.device_id(), *first.device_id());
    assert_ne!(*again.access_token(), *first.access_token());
    // The name had not changed, so it was not set a second time.
    let puts =
        r.hs.state()
            .lock()
            .unwrap()
            .calls()
            .iter()
            .filter(|c| c.starts_with("PUT "))
            .count();
    assert_eq!(puts, 1);
}

#[test]
fn everyone_on_the_box_gets_an_account_once_and_the_held_are_left_out() {
    let r = rig();
    add(&r.people, "matus");
    add(&r.people, "eva");
    add(&r.people, "jan");
    let mut marks = std::collections::BTreeMap::new();
    marks.insert("jan".to_string(), vec![crate::people::LOCKED]);
    r.people.set_marks(&marks).unwrap();
    let listed = r.chat.people(&r.people.list().unwrap()).unwrap();
    let ids: Vec<&str> = listed.iter().filter_map(|p| p["userId"].as_str()).collect();
    assert_eq!(ids, ["@eva:mattbox.local", "@matus:mattbox.local"]);
    assert_eq!(r.hs.state().lock().unwrap().accounts()["eva"], "eva");
    // A second look asks the homeserver nothing new.
    let before = r.hs.state().lock().unwrap().calls().len();
    r.chat.people(&r.people.list().unwrap()).unwrap();
    assert_eq!(r.hs.state().lock().unwrap().calls().len(), before);
}

#[test]
fn a_device_id_that_is_not_one_is_not_passed_on() {
    let r = rig();
    let s = r
        .chat
        .session(&person("eva", "", &[]), Some("../../x\r\nEvil: 1"), None)
        .unwrap();
    assert!(s.device_id().starts_with("DEV"));
    // An empty display name falls back to the sign-in name.
    assert_eq!(r.hs.state().lock().unwrap().accounts()["eva"], "eva");
}

#[test]
fn a_held_person_gets_no_chat() {
    let r = rig();
    let err = r
        .chat
        .session(&person("eva", "Eva", &[crate::people::LOCKED]), None, None)
        .unwrap_err();
    assert_eq!(err.status(), 403);
    assert_eq!(r.hs.state().lock().unwrap().calls().len(), 0);
}

#[test]
fn chat_off_and_chat_starting_say_so() {
    assert!(matches!(
        Chat::off().session(&person("a", "", &[]), None, None),
        Err(ChatError::Off)
    ));
    assert_eq!(Chat::off().view()["reason"], "off");
    let r = rig();
    r.hs.state().lock().unwrap().set_down(true);
    assert!(matches!(
        r.chat.session(&person("a", "", &[]), None, None),
        Err(ChatError::NotUp)
    ));
    assert_eq!(r.chat.view()["reason"], "starting");
}
