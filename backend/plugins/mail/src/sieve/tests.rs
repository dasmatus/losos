use super::*;
use alloc::string::{String, ToString};
use alloc::{format, vec, vec::Vec};
use serde_json::json;

fn folders() -> Vec<String> {
    vec!["a".into(), "b".into(), "i".into()]
}

fn filter() -> Filter {
    Filter {
        name: "Eva".into(),
        enabled: true,
        match_: Match::All,
        conditions: vec![Condition {
            field: Field::From,
            value: "eva@".into(),
        }],
        move_to: Some("i".into()),
        mark_read: false,
        flag: true,
    }
}

#[test]
fn a_filter_is_read_with_its_defaults() {
    let doc = json!({ "filters": [{
        "name": "  Eva  ",
        "conditions": [{ "field": "from", "value": " eva@ " }],
        "moveTo": "i",
        "flag": true,
    }] });
    assert_eq!(parse_filters(&doc, &folders()).unwrap(), vec![filter()]);
    let mut spelled = doc;
    for key in ["enabled", "match", "markRead"] {
        spelled["filters"][0][key] = Value::Null;
    }
    let read = parse_filters(&spelled, &folders()).unwrap();
    assert_eq!(read, vec![filter()]);
}

#[test]
fn filters_that_cannot_work_are_refused_by_name() {
    let refused = |f: Value| {
        parse_filters(&json!({ "filters": [f] }), &folders())
            .unwrap_err()
            .0
    };
    let base =
        json!({ "name": "X", "conditions": [{ "field": "subject", "value": "a" }], "flag": true });
    let with = |k: &str, v: Value| {
        let mut f = base.clone();
        f[k] = v;
        f
    };
    assert!(refused(with("conditions", json!([]))).contains("no condition"));
    assert!(refused(with("moveTo", json!("zz"))).contains("not there"));
    assert!(refused(with("flag", json!(false))).contains("does nothing"));
    // One that is off may do nothing yet: a folder it filed into went.
    let mut off = with("flag", json!(false));
    off["enabled"] = json!(false);
    assert!(parse_filters(&json!({ "filters": [off] }), &folders()).is_ok());
    assert!(refused(with("name", json!(" "))).contains("empty"));
    assert!(refused(with("name", json!("a\u{7}b"))).contains("cannot be typed"));
    assert!(refused(with("name", json!("x".repeat(201)))).contains("longer"));
    assert!(refused(with(
        "conditions",
        json!([{ "field": "body", "value": "a" }])
    ))
    .contains("shape"));
    assert!(refused(with("extra", json!(1))).contains("shape"));
    let many = vec![base.clone(); MAX_FILTERS + 1];
    assert!(parse_filters(&json!({ "filters": many }), &folders()).is_err());
    assert!(parse_filters(&json!({}), &folders()).is_err());
}

#[test]
fn the_script_sets_flags_before_it_files_and_stops() {
    let s = script(&[filter()], &|id| {
        (id == "i").then(|| "LosOS box".to_string())
    });
    let body: Vec<&str> = s.lines().skip(1).collect();
    assert_eq!(
        body,
        [
            r#"require ["fileinto", "imap4flags", "mailbox", "mailboxid"];"#,
            "",
            "# Eva",
            r#"if allof (header :contains "from" "eva@") {"#,
            r#"  addflag ["\\Flagged"];"#,
            r#"  fileinto :mailboxid "i" "LosOS box";"#,
            "  stop;",
            "}",
        ]
    );
}

#[test]
fn a_filter_without_a_folder_keeps_the_message() {
    let f = Filter {
        match_: Match::Any,
        conditions: vec![
            Condition {
                field: Field::To,
                value: "team".into(),
            },
            Condition {
                field: Field::Subject,
                value: "say \"hi\" \\o/".into(),
            },
        ],
        move_to: None,
        mark_read: true,
        flag: true,
        ..filter()
    };
    let s = script(&[f], &|_| None);
    assert!(s.contains(r#"if anyof (header :contains ["to", "cc"] "team", header :contains "subject" "say \"hi\" \\o/") {"#), "{s}");
    assert!(s.contains(r#"  addflag ["\\Seen", "\\Flagged"];"#), "{s}");
    assert!(s.contains("  keep;\n  stop;"), "{s}");
}

#[test]
fn a_folder_gone_falls_back_to_the_inbox() {
    let s = script(&[filter()], &|_| None);
    assert!(s.contains(r#"fileinto :mailboxid "i" "INBOX";"#), "{s}");
}

#[test]
fn filters_that_are_off_ride_in_the_comment_only() {
    let off = Filter {
        enabled: false,
        ..filter()
    };
    let s = script(core::slice::from_ref(&off), &|_| None);
    assert_eq!(s.lines().count(), 1, "{s}");
    assert_eq!(from_script(&s), vec![off]);
}

#[test]
fn the_filters_come_back_from_the_script() {
    let fs = vec![
        filter(),
        Filter {
            name: "Line\nbreak".into(),
            ..filter()
        },
    ];
    let s = script(&fs, &|_| Some("x".into()));
    assert_eq!(from_script(&s), fs);
    // The name's comment stays on one line.
    assert!(s.contains("# Line break\n"));
    assert_eq!(from_script("require \"fileinto\";\n"), vec![]);
    assert_eq!(from_script(&format!("{HEADER}not base64\n")), vec![]);
    assert_eq!(from_script(""), vec![]);
}
