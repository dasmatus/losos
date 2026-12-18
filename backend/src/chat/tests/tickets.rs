//! Tests of the single sign-on tickets lososd hands Synapse.

use super::*;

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

#[test]
fn a_single_sign_on_ticket_opens_one_sign_in_for_its_app() {
    let r = rig();
    add(&r.people, "eva");
    let eva = person("eva", "Eva <&>", &[]);
    let app = "https://app.example/#/login?x=1&y=2";
    let next = r.chat.sso_ticket(&r.people, &eva, app).unwrap();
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

    let again = r.chat.sso_ticket(&r.people, &eva, app).unwrap();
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
        .sso_ticket(
            &r.people,
            &person("eva", "Eva", &[crate::people::LOCKED]),
            app
        )
        .is_err());
    assert!(r.chat.sso_ticket(&r.people, &eva, "").is_err());
}
