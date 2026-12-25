use super::super::report::Report;
use super::super::{App, Hold, Reason};
use super::{Act, Document, Filed, Limit, NewReport, Refused, State};
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

fn new(reason: Reason, reference: &str) -> NewReport {
    NewReport::build()
        .app(App::Mail)
        .about(Some("eva".into()))
        .reference(reference.into())
        .reason(reason)
        .note(String::new())
        .done()
}

fn file(doc: &mut Document, by: &str, report: NewReport, now: u64) -> Result<String, Refused> {
    doc.file(by, report, now).map(|filed| match filed {
        Filed::New { id, .. } | Filed::Repeat(id) => id,
    })
}

#[test]
fn a_child_report_can_only_be_hidden() {
    let mut doc = Document::default();
    let id = file(&mut doc, "ada", new(Reason::Child, "Mabc"), 10).unwrap();
    for act in [Act::Dismiss, Act::Resolve, Act::Release] {
        assert!(doc.settle(&id, act, "mo", 11).is_err(), "{act:?}");
    }
    let hidden = doc.settle(&id, Act::Hide, "mo", 12).unwrap();
    assert_eq!(hidden.state(), State::Hidden);
    assert!(doc.settle(&id, Act::Hide, "mo", 13).is_err());
    assert!(doc.settle(&id, Act::Release, "mo", 14).is_err());
    // Where the app cannot hide it from here, it is closed once it has
    // gone to the police, and still never dismissed.
    let mut cloud = new(Reason::Child, "file");
    cloud.set_app(App::Cloud);
    let id = file(&mut doc, "ada", cloud, 20).unwrap();
    assert!(doc.settle(&id, Act::Hide, "mo", 21).is_err());
    assert!(doc.settle(&id, Act::Dismiss, "mo", 21).is_err());
    let closed = doc.settle(&id, Act::Resolve, "mo", 22).unwrap();
    assert_eq!(closed.state(), State::Resolved);
}

#[test]
fn the_queue_puts_open_child_reports_first() {
    let mut doc = Document::default();
    let spam = file(&mut doc, "ada", new(Reason::Spam, "1"), 10).unwrap();
    let child = file(&mut doc, "ada", new(Reason::Child, "2"), 5).unwrap();
    let abuse = file(&mut doc, "bob", new(Reason::Abuse, "3"), 20).unwrap();
    doc.settle(&abuse, Act::Dismiss, "mo", 21).unwrap();
    let ids: Vec<String> = doc.into_queue().into_iter().map(Report::into_id).collect();
    assert_eq!(ids, [child, spam, abuse]);
}

#[test]
fn a_repeat_is_one_report_and_a_flood_is_refused() {
    let mut doc = Document::default();
    let first = doc.file("ada", new(Reason::Spam, "x"), 1).unwrap();
    let (id, words) = ("r1".into(), "spam in mail".into());
    assert_eq!(first, Filed::New { id, words });
    let again = doc.file("ada", new(Reason::Spam, "x"), 2).unwrap();
    assert_eq!(again, Filed::Repeat("r1".into()));
    for slot in 1..Limit::OpenPerReporter.value() {
        file(&mut doc, "ada", new(Reason::Spam, &format!("m{slot}")), 3).unwrap();
    }
    let refused = file(&mut doc, "ada", new(Reason::Spam, "one more"), 4).unwrap_err();
    assert_eq!(refused.status(), 429);
    assert!(file(&mut doc, "bob", new(Reason::Spam, "one more"), 4).is_ok());
}

#[test]
fn a_full_queue_gives_up_its_oldest_closed_report() {
    let mut doc = Document::default();
    let most = Limit::Reports.value();
    for slot in 0..most {
        let by = format!("person{}", slot / 10);
        file(&mut doc, &by, new(Reason::Spam, &format!("m{slot}")), 1).unwrap();
    }
    let refused = file(&mut doc, "eva", new(Reason::Spam, "late"), 2).unwrap_err();
    assert_eq!(refused.status(), 429);
    doc.settle("r7", Act::Dismiss, "mo", 3).unwrap();
    let id = file(&mut doc, "eva", new(Reason::Spam, "late"), 4).unwrap();
    assert_eq!(id, format!("r{}", most + 1));
    assert!(doc.find("r7").is_none() && doc.find("r6").is_some());
}

#[test]
fn hiding_works_for_mail_and_profiles_and_release_only_for_mail() {
    let mut doc = Document::default();
    let mut cloud = new(Reason::Abuse, "file");
    cloud.set_app(App::Cloud);
    let id = file(&mut doc, "ada", cloud, 1).unwrap();
    assert!(doc.settle(&id, Act::Hide, "mo", 2).is_err());
    let mail = file(&mut doc, "ada", new(Reason::Spam, "M1"), 1).unwrap();
    doc.settle(&mail, Act::Hide, "mo", 2).unwrap();
    let free = doc.settle(&mail, Act::Release, "mo", 3).unwrap();
    assert_eq!(free.state(), State::Resolved);
}

#[test]
fn a_suspension_ends_only_once_the_account_is_open() {
    let hold = |until| {
        Hold::build()
            .at(1)
            .by("mo".into())
            .until(until)
            .reason(String::new())
            .done()
    };
    let mut doc = Document::default();
    doc.hold("bob", |holds| holds.set_suspended(Some(hold(Some(2)))));
    doc.hold("eva", |holds| holds.set_muted(Some(hold(Some(3)))));
    doc.hold("cid", |holds| holds.set_muted(Some(hold(None))));
    assert!(doc.lift_due(2, |_| false).is_empty());
    let lifted = doc.lift_due(3, |name| name == "bob");
    assert_eq!(
        (lifted.back(), lifted.unmuted()),
        (&vec!["bob".into()], &vec!["eva".into()])
    );
    let left: Vec<String> = doc.into_holds().into_keys().collect();
    assert_eq!(left, ["cid"]);
}

#[test]
fn held_mail_is_kept_per_person_and_forgotten_with_them() {
    let mut doc = Document::default();
    doc.hold_mail("ada", "M1", true);
    assert!(doc.is_held("ada", "M1"));
    assert!(!doc.is_held("bob", "M1"));
    doc.hold_mail("ada", "M1", false);
    assert!(!doc.is_held("ada", "M1"));
    doc.hold_mail("ada", "M2", true);
    assert!(doc.forget("ada"));
    assert!(!doc.is_held("ada", "M2"));
    assert!(!doc.forget("ada"));
}
