use super::{App, NewReport, Refused};
use serde_json::{json, Value};

fn parse(doc: &Value) -> Result<NewReport, Refused> {
    NewReport::parse(doc, |name| {
        name.bytes().all(|byte| byte.is_ascii_lowercase())
    })
}

#[test]
fn a_report_is_a_reference_and_a_reason() {
    let report = parse(&json!({
        "app": "mail", "ref": "Mabc", "reason": "spam", "about": "eva", "note": " buy now "
    }))
    .unwrap();
    assert_eq!(report.app, App::Mail);
    assert_eq!(report.note, "buy now");
    for refused in [
        json!({"app": "fax", "ref": "x", "reason": "spam"}),
        json!({"app": "mail", "ref": "", "reason": "spam"}),
        json!({"app": "mail", "ref": "x", "reason": "rude"}),
        json!({"app": "mail", "ref": "x", "reason": "spam", "about": "Eva!"}),
    ] {
        assert_eq!(parse(&refused).unwrap_err().status(), 400);
    }
}

#[test]
fn a_child_report_keeps_no_words() {
    let report = parse(&json!({
        "app": "mail", "ref": "Mabc", "reason": "child", "note": "what I saw"
    }))
    .unwrap();
    assert_eq!(report.note, "");
}
