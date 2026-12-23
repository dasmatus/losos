//! Tests of closing accounts, sign-in, muting, reports and encoding.

use super::*;

#[test]
fn closing_an_account_signs_every_device_out() {
    let r = rig();
    let p = person("eva", "Eva", &[]);
    let a = r.chat.session(&p, None, None).unwrap();
    let b = r.chat.session(&p, None, None).unwrap();
    let other = r
        .chat
        .session(&person("matus", "M", &[]), None, None)
        .unwrap();
    r.chat.close("eva").unwrap();
    let state = r.hs.state.lock().unwrap();
    assert!(!state.tokens.contains_key(&a.access_token));
    assert!(!state.tokens.contains_key(&b.access_token));
    assert!(state.tokens.contains_key(&other.access_token));
    drop(state);
    // Someone who never used chat has nothing to close.
    r.chat.close("nobody").unwrap();
}

#[test]
fn authorize_wants_a_live_sign_in_of_the_token_s_own_person() {
    let r = rig();
    add(&r.people, "eva");
    add(&r.people, "matus");
    let eva = r
        .chat
        .session(&person("eva", "Eva", &[]), None, None)
        .unwrap();
    let matus = r
        .chat
        .session(&person("matus", "M", &[]), None, None)
        .unwrap();

    // No cookie, or LosOS Login does not know it: sign in.
    let mut no_cookie = asked();
    no_cookie.cookie = None;
    assert_eq!(
        r.chat
            .authorize(&r.people, &no_cookie, Some(&eva.access_token), &|_| false)
            .unwrap(),
        Verdict::SignIn
    );
    assert_eq!(
        r.chat
            .authorize(&r.people, &asked(), Some(&eva.access_token), &|_| false)
            .unwrap(),
        Verdict::SignIn
    );

    *r.gate.0.lock().unwrap() = Some(("eva".into(), vec![]));
    assert_eq!(
        r.chat
            .authorize(&r.people, &asked(), Some(&eva.access_token), &|_| false)
            .unwrap(),
        Verdict::Allow
    );
    // No token at all (the versions, a login flow): the sign-in is enough.
    assert_eq!(
        r.chat
            .authorize(&r.people, &asked(), None, &|_| false)
            .unwrap(),
        Verdict::Allow
    );
    // Someone else's token in Eva's browser.
    assert_eq!(
        r.chat
            .authorize(&r.people, &asked(), Some(&matus.access_token), &|_| false)
            .unwrap(),
        Verdict::Refuse
    );
    // A token the homeserver forgot goes on, so it can say so itself.
    assert_eq!(
        r.chat
            .authorize(&r.people, &asked(), Some("stale"), &|_| false)
            .unwrap(),
        Verdict::Allow
    );

    // Muted: she keeps reading, and nothing she says reaches a room.
    let mut say = asked();
    say.original_method = "PUT".into();
    say.original_url =
        "https://mattbox.local/_matrix/client/v3/rooms/!r:mattbox/send/m.room.message/1".into();
    let muted = |name: &str| name == "eva";
    assert_eq!(
        r.chat
            .authorize(&r.people, &asked(), Some(&eva.access_token), &muted)
            .unwrap(),
        Verdict::Allow
    );
    assert_eq!(
        r.chat
            .authorize(&r.people, &say, Some(&eva.access_token), &muted)
            .unwrap(),
        Verdict::Refuse
    );
    assert_eq!(
        r.chat
            .authorize(&r.people, &say, Some(&eva.access_token), &|_| false)
            .unwrap(),
        Verdict::Allow
    );

    // Held to her own account.
    *r.gate.0.lock().unwrap() = Some(("eva".into(), vec![crate::people::LOCKED.into()]));
    assert_eq!(
        r.chat
            .authorize(&r.people, &asked(), Some(&eva.access_token), &|_| false)
            .unwrap(),
        Verdict::Refuse
    );

    // Removed from the box while LosOS Login still had her session.
    *r.gate.0.lock().unwrap() = Some(("eva".into(), vec![]));
    r.people.remove("eva", Some("matus")).unwrap();
    assert_eq!(
        r.chat
            .authorize(&r.people, &asked(), Some(&eva.access_token), &|_| false)
            .unwrap(),
        Verdict::SignIn
    );
}

#[test]
fn what_a_muted_person_may_not_send() {
    let base = "/_matrix/client/v3/rooms/!r:mattbox";
    for (method, url) in [
        ("PUT", format!("{base}/send/m.room.message/7")),
        ("PUT", format!("{base}/send/m.reaction/8")),
        ("PUT", format!("{base}/state/m.room.topic/")),
        ("PUT", format!("{base}/redact/$e/9")),
        ("POST", format!("{base}/invite")),
        ("POST", "/_matrix/client/v3/createRoom".to_string()),
        (
            "PUT",
            "/_matrix/client/v3/profile/@eva:mattbox/displayname".to_string(),
        ),
        (
            "POST",
            "/_matrix/media/v3/upload?filename=a.png".to_string(),
        ),
    ] {
        assert!(speaks(method, &url), "{method} {url}");
    }
    for (method, url) in [
        ("GET", format!("{base}/messages")),
        ("GET", "/_matrix/client/v3/sync".to_string()),
        ("POST", format!("{base}/receipt/m.read/$e")),
        ("POST", format!("{base}/read_markers")),
        ("PUT", format!("{base}/typing/@eva:mattbox")),
        ("POST", "/_matrix/client/v3/keys/upload".to_string()),
    ] {
        // Key uploads keep encryption working; typing says nothing.
        assert!(!speaks(method, &url), "{method} {url}");
    }
}

#[test]
fn a_chat_report_names_its_room_and_event() {
    assert_eq!(
        event_ref("!abc:mattbox/$ev_1-x"),
        Some(("!abc:mattbox", "$ev_1-x"))
    );
    // Room version 12: the id names no server.
    let hashed = "!Nm-jCFJ2koH0EWUp1O-cQBdALxPqbJYVUnshdvZTtw0";
    assert_eq!(event_ref(&format!("{hashed}/$ev")), Some((hashed, "$ev")));
    assert_eq!(event_ref("$ev"), None);
    assert_eq!(event_ref("!abc:mattbox/ev"), None);
    assert_eq!(event_ref("abc/$ev"), None);
    assert_eq!(event_ref("!abc:mattbox/$a/b"), None);
}

#[test]
fn encoding_keeps_only_unreserved_bytes() {
    assert_eq!(encode("@matus:mattbox.local"), "%40matus%3Amattbox.local");
    assert_eq!(encode("!abc:h"), "%21abc%3Ah");
    assert_eq!(encode("$ev/../x"), "%24ev%2F..%2Fx");
}
