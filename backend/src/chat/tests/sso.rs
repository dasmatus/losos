//! Tests of single sign-on for other Matrix apps.

use super::*;

impl Rig {
    /// A token Synapse gave another Matrix app (single sign-on), not one of
    /// lososd's page sessions.
    fn app_token(&self, name: &str) -> String {
        let mut s = self.hs.state.lock().unwrap();
        s.next += 1;
        let n = s.next;
        let t = format!("app{n}");
        s.tokens
            .insert(t.clone(), (format!("@{name}:{SERVER}"), format!("APP{n}")));
        t
    }
}

#[test]
fn another_matrix_app_needs_only_its_token_and_a_live_person() {
    let r = rig();
    add(&r.people, "eva");
    add(&r.people, "matus");
    let page = r
        .chat
        .session(&person("eva", "Eva", &[]), None, None)
        .unwrap();
    let mut none = asked();
    none.cookie = None;
    let ask = |a: &Asked, t: Option<&str>, muted: &dyn Fn(&str) -> bool| {
        r.chat.authorize(&r.people, a, t, muted).unwrap()
    };
    // Before any single sign-on every device is a page's, Element's too.
    let early = r.app_token("eva");
    assert_eq!(ask(&none, Some(&early), &|_| false), Verdict::SignIn);
    r.chat
        .sso_ticket(
            &r.people,
            &person("eva", "Eva", &[]),
            "http://element.test/",
        )
        .unwrap();
    assert_eq!(ask(&none, Some(&early), &|_| false), Verdict::SignIn);
    let app = r.app_token("eva");

    assert_eq!(ask(&none, Some(&app), &|_| false), Verdict::Allow);
    // The page's own device still wants LosOS Login.
    assert_eq!(
        ask(&none, Some(&page.access_token), &|_| false),
        Verdict::SignIn
    );
    // Unknown tokens never reach the homeserver unchecked.
    assert_eq!(ask(&none, Some("stale"), &|_| false), Verdict::SignIn);
    // No token: the steps of signing in, nothing else.
    assert_eq!(ask(&none, None, &|_| false), Verdict::SignIn);
    for (method, url) in [
        ("GET", "https://mattbox.local/_matrix/client/versions"),
        ("GET", "https://mattbox.local/_matrix/client/v3/login"),
        ("POST", "https://mattbox.local/_matrix/client/v3/login"),
        (
            "GET",
            "https://mattbox.local/_matrix/client/r0/login/cas/ticket?ticket=x",
        ),
        (
            "GET",
            "https://mattbox.local/_matrix/client/v3/login/sso/redirect/cas?redirectUrl=x",
        ),
    ] {
        let mut a = none.clone();
        a.original_method = method.into();
        a.original_url = url.into();
        assert_eq!(ask(&a, None, &|_| false), Verdict::Allow, "{method} {url}");
    }
    let mut register = none.clone();
    register.original_method = "POST".into();
    register.original_url = "https://mattbox.local/_matrix/client/v3/register".into();
    assert_eq!(ask(&register, None, &|_| false), Verdict::SignIn);

    // Muted: reads, never speaks.
    let mut say = none.clone();
    say.original_method = "PUT".into();
    say.original_url =
        "https://mattbox.local/_matrix/client/v3/rooms/!r:mattbox/send/m.room.message/1".into();
    assert_eq!(ask(&say, Some(&app), &|n| n == "eva"), Verdict::Refuse);
    assert_eq!(ask(&none, Some(&app), &|n| n == "eva"), Verdict::Allow);

    // Held, then removed.
    r.people.ensure_group("eva", crate::people::LOCKED).unwrap();
    assert_eq!(ask(&none, Some(&app), &|_| false), Verdict::Refuse);
    r.people.remove("eva", Some("matus")).unwrap();
    assert_eq!(ask(&none, Some(&app), &|_| false), Verdict::Refuse);
}

#[test]
fn page_devices_are_kept_across_a_restart() {
    let r = rig();
    add(&r.people, "eva");
    let eva = person("eva", "Eva", &[]);
    r.chat
        .sso_ticket(&r.people, &eva, "http://element.test/")
        .unwrap();
    let app = r.app_token("eva");
    let page = r
        .chat
        .session(&person("eva", "Eva", &[]), None, None)
        .unwrap();
    let config = Config {
        homeserver: "127.0.0.1:8008".into(),
        server_name: SERVER.into(),
        as_token_file: r._dir.path().join("as_token"),
        login: "127.0.0.1:9091".into(),
        federation: false,
        page_devices: Some(r._dir.path().join("page-devices.json")),
    };
    let again = Chat::new(config, Box::new(r.hs.clone()), Box::new(r.gate.clone()));
    let mut none = asked();
    none.cookie = None;
    assert_eq!(
        again
            .authorize(&r.people, &none, Some(&page.access_token), &|_| false)
            .unwrap(),
        Verdict::SignIn
    );
    assert_eq!(
        again
            .authorize(&r.people, &none, Some(&app), &|_| false)
            .unwrap(),
        Verdict::Allow
    );
    // A list that does not read: every device is a page's again.
    std::fs::write(r._dir.path().join("page-devices.json"), "not json").unwrap();
    let broken = Config {
        homeserver: "127.0.0.1:8008".into(),
        server_name: SERVER.into(),
        as_token_file: r._dir.path().join("as_token"),
        login: "127.0.0.1:9091".into(),
        federation: false,
        page_devices: Some(r._dir.path().join("page-devices.json")),
    };
    let broken = Chat::new(broken, Box::new(r.hs.clone()), Box::new(r.gate.clone()));
    assert_eq!(
        broken
            .authorize(&r.people, &none, Some(&app), &|_| false)
            .unwrap(),
        Verdict::SignIn
    );
}

#[test]
fn one_person_holds_only_a_few_waiting_tickets() {
    let r = rig();
    add(&r.people, "eva");
    add(&r.people, "matus");
    let eva = person("eva", "Eva", &[]);
    for _ in 0..4 {
        r.chat
            .sso_ticket(&r.people, &eva, "http://element.test/")
            .unwrap();
    }
    assert!(r
        .chat
        .sso_ticket(&r.people, &eva, "http://element.test/")
        .is_err());
    let matus = person("matus", "Matus", &[]);
    assert!(r
        .chat
        .sso_ticket(&r.people, &matus, "http://element.test/")
        .is_ok());
}
