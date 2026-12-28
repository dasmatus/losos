//! Moderation over its two files.

use super::*;
use losos_chat_core::moderation::Entry;
use losos_chat_core::moderation::Report;

fn store() -> (assert_fs::TempDir, Moderation) {
    let dir = assert_fs::TempDir::new().unwrap();
    let m = Moderation::new(dir.path().join("m.json"), dir.path().join("m.log"));
    (dir, m)
}

fn new(reason: Reason, reference: &str) -> NewReport {
    NewReport::build()
        .app(App::Mail)
        .about(Some("eva".into()))
        .reference(reference.into())
        .reason(reason)
        .note("rude".into())
        .done()
}

#[test]
fn the_queue_puts_open_child_reports_first() {
    let (_d, m) = store();
    let spam = m.report("ada", new(Reason::Spam, "1"), 10).unwrap();
    let child = m.report("ada", new(Reason::Child, "2"), 5).unwrap();
    let abuse = m.report("bob", new(Reason::Abuse, "3"), 20).unwrap();
    m.settle(&abuse, Act::Dismiss, "mo", 21).unwrap();
    let ids: Vec<String> = m.reports().into_iter().map(Report::into_id).collect();
    assert_eq!(ids, vec![child, spam, abuse]);
}

#[test]
fn a_repeat_is_one_report_and_a_flood_is_refused() {
    let (_d, m) = store();
    let a = m.report("ada", new(Reason::Spam, "x"), 1).unwrap();
    assert_eq!(m.report("ada", new(Reason::Spam, "x"), 2).unwrap(), a);
    for i in 1..Limit::OpenPerReporter.value() {
        m.report("ada", new(Reason::Spam, &format!("m{i}")), 3)
            .unwrap();
    }
    let e = m
        .report("ada", new(Reason::Spam, "one more"), 4)
        .unwrap_err();
    assert_eq!(e.downcast_ref::<Refused>().unwrap().status(), 429);
    assert!(m.report("bob", new(Reason::Spam, "one more"), 4).is_ok());
}

#[test]
fn holds_end_on_time_and_the_log_says_so() {
    let (_d, m) = store();
    let hold = |until| {
        Hold::build()
            .at(100)
            .by("mo".into())
            .until(until)
            .reason("flooding".into())
            .done()
    };
    m.mute("eva", hold(Some(200))).unwrap();
    m.suspend("bob", hold(Some(150))).unwrap();
    m.suspend("cid", hold(None)).unwrap();
    assert!(m.muted("eva", 199).is_some());
    assert!(m.muted("eva", 200).is_none());
    assert!(m.suspended("cid", u64::MAX - 1).is_some());
    let mut enabled = Vec::new();
    let back = m
        .lift_due(160, |n| {
            enabled.push(n.to_string());
            Ok(())
        })
        .unwrap();
    assert_eq!(back, vec!["bob".to_string()]);
    assert_eq!(enabled, vec!["bob".to_string()]);
    assert!(m.holds().contains_key("eva"));
    m.lift_due(250, |_| Ok(())).unwrap();
    assert!(!m.holds().contains_key("eva"));
    assert!(m.holds().contains_key("cid"));
    let log: Vec<String> = m.log(10).into_iter().map(Entry::into_action).collect();
    assert_eq!(
        log,
        vec![
            "mute ended",
            "suspension ended",
            "suspend",
            "suspend",
            "mute"
        ]
    );
    assert_eq!(*m.log(10)[3].detail(), "until 150: flooding");
}

#[test]
fn a_suspension_that_cannot_end_stays() {
    let (_d, m) = store();
    m.suspend(
        "bob",
        Hold::build()
            .at(1)
            .by("mo".into())
            .until(Some(2))
            .reason(String::new())
            .done(),
    )
    .unwrap();
    assert_eq!(m.lift_due(3, |_| anyhow::bail!("disk")).unwrap().len(), 0);
    assert!(m.holds()["bob"].suspended().is_some());
}

#[test]
fn held_mail_is_kept_per_person_and_forgotten_with_them() {
    let (_d, m) = store();
    m.hold_mail("ada", "M1", true).unwrap();
    assert!(m.is_held("ada", "M1"));
    assert!(!m.is_held("bob", "M1"));
    m.hold_mail("ada", "M1", false).unwrap();
    assert!(!m.is_held("ada", "M1"));
    m.hold_mail("ada", "M2", true).unwrap();
    m.forget("ada").unwrap();
    assert!(!m.is_held("ada", "M2"));
}

#[test]
fn a_report_about_a_name_the_box_cannot_have_is_refused() {
    let parse = |about: &str| {
        let doc = serde_json::json!({
            "app": "mail", "ref": "x", "reason": "spam", "about": about,
        });
        NewReport::parse(&doc, |name| crate::people::validate_name(name).is_ok())
    };
    assert_eq!(parse("eva").unwrap().about().as_deref(), Some("eva"));
    assert_eq!(parse("Eva!").unwrap_err().status(), 400);
}
