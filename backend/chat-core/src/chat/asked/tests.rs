use super::{Asked, Refusal};
use alloc::format;
use alloc::string::{String, ToString};

fn asked(method: &str, url: &str) -> Asked {
    Asked {
        original_method: method.into(),
        original_url: url.into(),
        ..Asked::default()
    }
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
        assert!(asked(method, &url).speaks(), "{method} {url}");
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
        assert!(!asked(method, &url).speaks(), "{method} {url}");
    }
}

#[test]
fn a_held_person_is_refused_before_anyone_asks_about_a_mute() {
    let say = asked("PUT", "/_matrix/client/v3/rooms/!r/send/m.room.message/1");
    let read = asked("GET", "/_matrix/client/v3/sync");
    let never = || -> bool { unreachable!("a held person's mute is not read") };
    assert_eq!(read.refusal(true, never), Some(Refusal::Held));
    assert_eq!(say.refusal(false, || true), Some(Refusal::Muted));
    assert_eq!(read.refusal(false, || true), None);
    assert_eq!(say.refusal(false, || false), None);
}

#[test]
fn signing_in_is_these_steps_and_nothing_else() {
    for (method, path) in [
        ("GET", "/_matrix/client/versions"),
        ("get", "/_matrix/client/v3/login"),
        ("POST", "/_matrix/client/r0/login"),
        ("GET", "/_matrix/client/r0/login/cas/ticket?ticket=x"),
        ("GET", "/_matrix/client/v3/login/sso/redirect/cas"),
    ] {
        assert!(asked(method, path).signs_in(), "{method} {path}");
        let whole = format!("https://mattbox.local{path}");
        assert!(asked(method, &whole).signs_in(), "{method} {whole}");
    }
    for (method, path) in [
        ("POST", "/_matrix/client/versions"),
        ("POST", "/_matrix/client/v3/register"),
        ("POST", "/_matrix/client/r0/login/cas/ticket"),
        ("GET", "/_matrix/client/v3/login/token"),
        ("GET", "/_matrix/client/v3/sync"),
    ] {
        assert!(!asked(method, path).signs_in(), "{method} {path}");
    }
}

#[test]
fn one_cookie_from_one_address_is_one_question() {
    let mut request = asked("GET", "/x");
    assert!(request.is_app());
    request.cookie = Some(String::new());
    assert!(request.is_app());
    request.cookie = Some("losos_session=abc".into());
    request.forwarded_for = "192.168.1.2".into();
    assert!(!request.is_app());
    assert_eq!(request.key(), "losos_session=abc\n192.168.1.2");
}
