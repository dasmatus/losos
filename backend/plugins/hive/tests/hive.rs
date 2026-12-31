//! The hive plugin's reading and checking, without a running service.

use losos_plugin_hive::{Service, Storage, Typed, View};
use serde_json::json;

struct Keys;

impl Keys {
    fn of(c: char) -> String {
        std::iter::repeat_n(c, 64).collect()
    }
}

#[test]
fn an_address_becomes_the_link_url() {
    let code = "abcd efgh-ijkm npqr stuv";
    let typed = |address: &str| Typed::from_body(&json!({ "address": address, "code": code }));
    let url = |address: &str| typed(address).map(|t| t.url().clone());
    assert_eq!(url("other.local").as_deref(), Some("ws://other.local:2334"));
    assert_eq!(
        url(" 192.168.1.7:9000/ ").as_deref(),
        Some("ws://192.168.1.7:9000")
    );
    assert_eq!(
        url("wss://other.local").as_deref(),
        Some("wss://other.local:2334")
    );
    assert_eq!(url("[fe80::1]").as_deref(), Some("ws://[fe80::1]:2334"));
    for bad in [
        "",
        "http://other.local",
        "other.local/pair?x",
        "a b",
        "x\tpeers",
    ] {
        assert_eq!(url(bad), None, "{bad:?}");
    }
    assert_eq!(
        typed("other.local").map(|t| t.code().clone()).as_deref(),
        Some("abcdefghijkmnpqrstuv")
    );
}

#[test]
fn a_code_is_twenty_letters_of_its_alphabet() {
    let code = |code: &str| Typed::from_body(&json!({ "address": "b.local", "code": code }));
    assert!(code("ABCDEFGHIJKMNPQRSTUV").is_some(), "upper case is fine");
    assert!(code("abcdefghijkmnpqrstu").is_none(), "19");
    assert!(
        code("abcdefghijklmnpqrstu").is_none(),
        "l is not in the alphabet"
    );
    assert!(code("abcdefghijkmnpqrstu\t").is_none());
    assert!(Typed::from_body(&json!({ "address": "b.local" })).is_none());
}

#[test]
fn the_view_marks_the_boxes_the_edge_moved_people_to() {
    let (a, b) = (Keys::of('a'), Keys::of('b'));
    let words = [
        "a.local",
        "ws://a.local:2334",
        &a,
        "b.local",
        "ws://b.local:2334",
        &b,
    ]
    .map(String::from)
    .to_vec();
    let edge = format!(
        r#"{{"key":"{}","standby":true,"peers":["{a}","{b}"]}}"#,
        Keys::of('c')
    );
    let view = View::from_parts(Some(words), Some(edge.as_bytes()), Some(&format!("{b}\n")));
    assert_eq!(
        view.json(),
        json!({
            "on": true, "standby": true, "key": Keys::of('c'),
            "peers": [
                { "name": "a.local", "url": "ws://a.local:2334", "key": a, "moved": false },
                { "name": "b.local", "url": "ws://b.local:2334", "key": b, "moved": true },
            ],
            "pool": [],
        })
    );
}

#[test]
fn a_service_that_does_not_answer_reads_as_off() {
    let view = View::from_parts(None, Some(b"{\"key\":\"<script>\"}"), None);
    assert_eq!(
        view.json(),
        json!({ "on": false, "standby": false, "key": null, "peers": [], "pool": [] })
    );
}

#[test]
fn ask_answers_are_read_by_exit_status_and_first_word() {
    assert_eq!(Service::words(0, "ok\n"), Ok(vec![]));
    assert_eq!(
        Service::words(0, "ok\tb.local\n"),
        Ok(vec!["b.local".to_string()])
    );
    let said = Service::words(1, "error\tno code is showing\n").expect_err("refused");
    assert_eq!((said.status(), said.message()), (409, "no code is showing"));
    let down = Service::words(3, "").expect_err("down");
    assert_eq!(down.status(), 503);
}

#[test]
fn a_pairing_code_goes_to_the_program_on_stdin_alone() {
    let code = "abcdefghijkmnpqrstuv";
    let command = Service::command(&["pair-type", "ws://b.local:2334", code]);
    let shown = format!("{command:?}");
    assert!(shown.contains(r#"args: ["ask", "-"]"#), "{shown}");
    assert!(!shown.contains(code), "{shown}");
    let line = format!("pair-type\tws://b.local:2334\t{code}\n").into_bytes();
    assert!(shown.contains(&format!("stdin: Some({line:?})")), "{shown}");
}

#[test]
fn only_a_whole_survey_is_passed_on() {
    let survey = json!({ "on": true, "total": 9, "boxes": [] });
    assert_eq!(
        Storage::told(0, &format!("{survey}\n")).as_ref(),
        Some(&survey)
    );
    for (status, line) in [
        (1, survey.to_string()),
        (0, "{\"on\":".into()),
        (0, "[]".into()),
    ] {
        assert_eq!(Storage::told(status, &line), None);
    }
}

#[test]
fn the_view_names_the_boxes_of_the_gateway() {
    let words = ["shed.local", "ws://shed.local:2334", &Keys::of('d')].map(String::from);
    let view = View::from_parts(Some(Vec::new()), None, None).with_pool(&words);
    let pool = json!([{ "name": "shed.local", "key": Keys::of('d') }]);
    assert_eq!(view.json()["pool"], pool);
}
