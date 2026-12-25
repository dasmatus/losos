use alloc::string::ToString;

use serde_json::{json, Value};

use super::fakes::{call, FakeBox};

#[test]
fn a_read_is_its_own_document_byte_for_byte() {
    let lososd = FakeBox::answering(&[("boxStatus", json!({ "ok": true }))]);
    let (text, failed) = call(&lososd, "box_status", &json!({}));
    assert!(!failed);
    assert_eq!(
        text,
        concat!(
            r#"{"answer":{"ok":true},"validation":{"tool":"box_status","route":"boxStatus","#,
            r#""options":{},"status":"read","#,
            r#""digest":"sha256:4062edaf750fb8074e7e83e0c9028c94e32468a8b6f1614774328ef045150f93","#,
            r#""document":{"ok":true},"matched":true}}"#
        )
    );
}

#[test]
fn a_write_is_looked_for_in_the_boxs_state() {
    let skill = json!({ "slug": "tax", "display": "Tax" });
    let lososd = FakeBox::answering(&[
        ("mutation tagSkill", json!({ "ok": true })),
        ("tagView", json!({ "skills": [skill] })),
    ]);
    let args = json!({ "slug": "tax", "display": "Tax", "prompt": "p" });
    let (text, _) = call(&lososd, "tag_skill", &args);
    let envelope: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(envelope["answer"], json!({ "ok": true }));
    assert_eq!(envelope["validation"]["status"], "written");
    assert_eq!(envelope["validation"]["document"], skill);
    assert_eq!(lososd.documents(), ["mutation tagSkill", "tagView"]);
}

#[test]
fn a_failure_is_a_sentence_and_no_document() {
    let (text, failed) = call(&FakeBox::default(), "box_status", &json!({}));
    assert!(failed);
    assert_eq!(
        text,
        concat!(
            r#"{"answer":{"error":"not yours"},"validation":{"tool":"box_status","#,
            r#""route":"boxStatus","options":{},"status":"failed","error":"not yours","#,
            r#""matched":false}}"#
        )
    );
}

#[test]
fn a_box_not_reached_is_said_and_a_write_warns() {
    let error = |lososd: &FakeBox, name: &str| {
        let (text, failed) = call(lososd, name, &json!({}));
        assert!(failed);
        let envelope: Value = serde_json::from_str(&text).unwrap();
        envelope["answer"]["error"].as_str().unwrap().to_string()
    };
    let broken = FakeBox::default().with_broken(Some("no curl".into()));
    // Nothing ran, so nothing was sent, a write or not.
    for name in ["box_status", "tag_ask"] {
        assert_eq!(error(&broken, name), "the box did not answer: no curl");
    }
    let late = FakeBox::default().with_cut_off(Some(28));
    assert_eq!(
        error(&late, "box_status"),
        "the box did not answer: timed out"
    );
    assert_eq!(
        error(&late, "tag_ask"),
        "the box did not answer: timed out; whether this was done is unknown, \
         so check before trying again"
    );
}
