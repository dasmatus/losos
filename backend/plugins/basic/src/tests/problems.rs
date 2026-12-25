//! The Problems pane: a report sent by forms, and a problem the handbook solves.

use super::*;

#[test]
fn a_problem_is_read_sent_and_dismissed_by_forms() {
    let mut f = Fake::owner();
    let at = "/api/basic/settings/problems";
    let route = "/api/basic/settings/{pane}";
    let problem = json!({
        "id": "0badc0de", "kind": "crashed", "unit": "eva-sync.service",
        "process": "eva-sync", "signal": "SEGV", "result": null,
        "title": "eva-sync.service crashed (SIGSEGV)", "first": 1_793_246_400u64,
        "last": 1_793_250_000u64, "count": 2, "dismissed": false,
        "documented": null, "sent": null
    });
    f.set(
        "/api/problems",
        json!({"reporting": {"repository": "dasmatus/losos"}, "problems": [problem.clone()]}),
    );
    let page = html(&get(&mut f, route, at));
    no_script(&page);
    assert!(page.contains("data-testid=\"problem\""));
    assert!(page.contains("href=\"/basic/settings/problems?read=0badc0de\""));
    assert!(page.contains("name=\"dismiss\" value=\"0badc0de\""));
    assert!(!page.contains("<dialog"));

    // Open: the report's whole text, and a form that sends it.
    f.set(
        "/api/problems/0badc0de",
        json!({"title": "eva-sync.service crashed (SIGSEGV) [0badc0de]",
               "body": "The whole report", "digest": "5ca1ab1e", "problem": problem}),
    );
    f.set("/api/problems/0badc0de/send", json!({"state": "idle"}));
    let r = handle_with(
        &mut f,
        &request("GET", route, at, "read=0badc0de", "", &[]),
        1000,
    );
    let page = html(&r);
    no_script(&page);
    assert!(page.contains("<dialog"));
    assert!(page.contains("The whole report"));
    assert!(page.contains("name=\"send\" value=\"0badc0de\""));
    assert!(page.contains("name=\"note\""));
    assert!(page.contains("name=\"digest\" value=\"5ca1ab1e\""));
    assert!(!page.contains("http-equiv=\"refresh\""));

    // Sent with a note: the box gets it as JSON, and the page opens again.
    let r = handle_with(
        &mut f,
        &request(
            "POST",
            route,
            at,
            "",
            "send=0badc0de&note=after+an+update&digest=5ca1ab1e",
            &[],
        ),
        1000,
    );
    assert_eq!(r.status, 303);
    assert_eq!(location(&r), "/basic/settings/problems?read=0badc0de");
    let sent = f.posted("/api/problems/0badc0de/send").unwrap();
    let sent: serde_json::Value = serde_json::from_str(&sent).unwrap();
    assert_eq!(
        sent,
        json!({"digest": "5ca1ab1e", "note": "after an update"})
    );

    // Waiting on GitHub: the code, a way to stop, and a page that looks again.
    f.set(
        "/api/problems/0badc0de/send",
        json!({"state": "sign-in", "uri": "https://github.com/login/device", "code": "ABCD-1234", "expires": 900}),
    );
    let page = html(&handle_with(
        &mut f,
        &request("GET", route, at, "read=0badc0de", "", &[]),
        1000,
    ));
    no_script(&page);
    assert!(page.contains("ABCD-1234"));
    assert!(page.contains("name=\"cancel\" value=\"0badc0de\""));
    assert!(page.contains("http-equiv=\"refresh\" content=\"3\""));

    // An id that is not one is never put in a path.
    let r = handle_with(
        &mut f,
        &request("POST", route, at, "", "dismiss=..%2Fpeople", &[]),
        1000,
    );
    assert_eq!(location(&r), "/basic/settings/problems");
    assert!(!f.calls().iter().any(|(_, p, _)| p.contains("people")));
    handle_with(
        &mut f,
        &request("POST", route, at, "", "dismiss=0badc0de", &[]),
        1000,
    );
    assert!(f.posted("/api/problems/0badc0de/dismiss").is_some());
}

#[test]
fn a_problem_the_handbook_solves_has_its_page_as_the_only_label() {
    let mut fake = Fake::owner();
    let problem = json!({
        "id": "773a51e2", "kind": "stood-still", "unit": null, "process": null,
        "signal": null, "result": null, "title": "The box stood still",
        "first": 1_793_246_400u64, "last": 1_793_246_400u64, "count": 1,
        "dismissed": false, "sent": null,
        "documented": {"page": "troubleshooting/stood-still",
                       "title": {"en": "The box stood still"}}
    });
    fake.set(
        "/api/problems",
        json!({"reporting": {"repository": "dasmatus/losos"}, "problems": [problem]}),
    );
    let page = html(&get(
        &mut fake,
        "/api/basic/settings/{pane}",
        "/api/basic/settings/problems",
    ));
    let row = page.split("data-testid=\"problem\"").nth(1).unwrap();
    assert!(row.contains("href=\"/handbook/troubleshooting/stood-still/\""));
    assert!(row.contains("problems.badge.documented"), "{row}");
    assert_eq!(row.matches("data-slot=\"badge\"").count(), 1, "{row}");
    assert!(!row.contains("read=773a51e2"));
}
