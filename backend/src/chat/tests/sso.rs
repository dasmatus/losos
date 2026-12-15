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
    let app = r.app_token("eva");
    let mut none = asked();
    none.cookie = None;
    let ask = |a: &Asked, t: Option<&str>, muted: &dyn Fn(&str) -> bool| {
        r.chat.authorize(&r.people, a, t, muted).unwrap()
    };

    assert_eq!(ask(&none, Some(&app), &|_| false), Verdict::Allow);
    // The page's own device still wants LosOS Login.
    assert_eq!(
        ask(&none, Some(&page.access_token), &|_| false),
        Verdict::SignIn
    );
    // Unknown tokens reach the homeserver, which says so itself.
    assert_eq!(ask(&none, Some("stale"), &|_| false), Verdict::Allow);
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
}

#[test]
fn a_single_sign_on_ticket_opens_one_sign_in_for_its_app() {
    let r = rig();
    add(&r.people, "eva");
    let eva = person("eva", "Eva <&>", &[]);
    let app = "https://app.example/#/login?x=1&y=2";
    let next = r.chat.sso_ticket(&eva, app).unwrap();
    let next = url::Url::parse(&format!("https://{SERVER}{next}")).unwrap();
    assert_eq!(next.path(), "/_matrix/client/r0/login/cas/ticket");
    let arg = |k: &str| {
        next.query_pairs()
            .find(|(n, _)| n == k)
            .map(|(_, v)| v.into_owned())
            .unwrap()
    };
    assert_eq!(arg("redirectUrl"), app);
    let ticket = arg("ticket");
    // The account is there before Synapse maps the name to it.
    assert!(r.hs.state.lock().unwrap().accounts.contains_key("eva"));

    // Synapse's service: its ticket address with the app's redirect,
    // encoded its own way (Python's urlencode).
    let service = format!(
        "https://{SERVER}/_matrix/client/r0/login/cas/ticket?redirectUrl=https%3A%2F%2Fapp.example%2F%23%2Flogin%3Fx%3D1%26y%3D2"
    );
    let wrong = service.replace("app.example", "evil.example");
    assert!(r
        .chat
        .cas_validate(&ticket, &wrong)
        .unwrap()
        .contains("INVALID_SERVICE"));
    // A refused check spends the ticket too.
    assert!(r
        .chat
        .cas_validate(&ticket, &service)
        .unwrap()
        .contains("INVALID_TICKET"));

    let again = r.chat.sso_ticket(&eva, app).unwrap();
    let again = url::Url::parse(&format!("https://{SERVER}{again}")).unwrap();
    let ticket = again
        .query_pairs()
        .find(|(n, _)| n == "ticket")
        .map(|(_, v)| v.into_owned())
        .unwrap();
    let yes = r.chat.cas_validate(&ticket, &service).unwrap();
    assert!(yes.contains("<cas:user>eva</cas:user>"), "{yes}");
    assert!(
        yes.contains("<cas:displayname>Eva &lt;&amp;&gt;</cas:displayname>"),
        "{yes}"
    );
    assert!(r
        .chat
        .cas_validate(&ticket, &service)
        .unwrap()
        .contains("INVALID_TICKET"));
    assert!(r
        .chat
        .cas_validate("ST-nothing", &service)
        .unwrap()
        .contains("INVALID_TICKET"));

    // Held: no ticket.
    assert!(r
        .chat
        .sso_ticket(&person("eva", "Eva", &[crate::people::LOCKED]), app)
        .is_err());
    assert!(r.chat.sso_ticket(&eva, "").is_err());
}
