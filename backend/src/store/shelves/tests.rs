use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender};

use super::super::{Catalogue, StoreKind, StoreList};
use super::*;

/// A wire that counts its calls and answers when the test lets it.
struct HeldWire {
    calls: Arc<AtomicUsize>,
    answers: Receiver<Result<String, String>>,
}

impl HeldWire {
    fn new(calls: &Arc<AtomicUsize>) -> (Sender<Result<String, String>>, Self) {
        let (send, answers) = std::sync::mpsc::channel();
        let calls = Arc::clone(calls);
        (send, Self { calls, answers })
    }
}

impl Wire for HeldWire {
    fn get(&mut self, _url: &str, _max: usize, _secs: u32) -> Result<String, String> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.answers.recv().unwrap_or_else(|_| Err("gone".into()))
    }
}

/// A Docker Hub search with one result.
fn postgres() -> String {
    r#"{"results":[{"repo_name":"postgres","is_official":true}]}"#.into()
}

fn shelf() -> Shelf {
    Shelf::Services(super::super::ServiceQuery::Postgres)
}

#[test]
fn a_look_answers_at_once_and_only_one_read_runs() {
    let shelves = Arc::new(Shelves::default());
    let calls = Arc::new(AtomicUsize::new(0));
    let (send, wire) = HeldWire::new(&calls);
    let first = shelves.look(&shelf(), Look::Now, wire);
    assert_eq!(first.items, None);
    assert!(first.reading && !first.failed);

    let (_unused, second_wire) = HeldWire::new(&calls);
    assert!(shelves.look(&shelf(), Look::Again, second_wire).reading);

    send.send(Ok(postgres())).unwrap();
    let (_unused, third_wire) = HeldWire::new(&calls);
    let shown = shelves.look(&shelf(), Look::Wait, third_wire);
    let items = shown.items.unwrap();
    assert_eq!(items[0].category.as_deref(), Some("databases"));
    assert!(!shown.reading);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert!(shelves.find(&items[0].id).is_some());
    assert!(shelves.find("service:dockerhub:else").is_none());
}

#[test]
fn a_failed_read_is_named_and_read_again_only_when_asked() {
    let shelves = Arc::new(Shelves::default());
    let calls = Arc::new(AtomicUsize::new(0));
    let (send, wire) = HeldWire::new(&calls);
    send.send(Err("404".into())).unwrap();
    let shown = shelves.look(&shelf(), Look::Wait, wire);
    assert!(shown.failed && shown.items.is_none());

    let (_unused, idle) = HeldWire::new(&calls);
    assert!(!shelves.look(&shelf(), Look::Now, idle).reading);
    let (send, wire) = HeldWire::new(&calls);
    assert!(shelves.look(&shelf(), Look::Again, wire).reading);
    send.send(Ok(postgres())).unwrap();
    let (_unused, idle) = HeldWire::new(&calls);
    assert!(shelves.look(&shelf(), Look::Wait, idle).items.is_some());
}

#[test]
fn old_rows_stay_when_the_next_read_fails() {
    let shelves = Arc::new(Shelves::default());
    let calls = Arc::new(AtomicUsize::new(0));
    let (send, wire) = HeldWire::new(&calls);
    send.send(Ok(postgres())).unwrap();
    shelves.look(&shelf(), Look::Wait, wire);
    shelves.lock().get_mut(&shelf()).unwrap().ended = None;

    let (send, wire) = HeldWire::new(&calls);
    send.send(Err("offline".into())).unwrap();
    let shown = shelves.look(&shelf(), Look::Wait, wire);
    assert!(shown.failed);
    assert_eq!(shown.items.unwrap().len(), 1);
}

#[test]
fn a_shelf_is_read_again_by_its_age() {
    let ended = Instant::now();
    let read = |failed| Kept {
        failed,
        ended: Some(ended),
        ..Kept::default()
    };
    let after = |minutes| ended + Duration::from_mins(minutes);
    assert!(!read(false).is_due(after(5 * 60), Look::Now));
    assert!(read(false).is_due(after(6 * 60), Look::Now));
    assert!(!read(false).is_due(after(1), Look::Again));
    assert!(!read(true).is_due(after(9), Look::Now));
    assert!(read(true).is_due(after(10), Look::Now));
    assert!(read(true).is_due(ended, Look::Again));

    let lost = Kept {
        reading: Some(ended),
        ..Kept::default()
    };
    assert!(!lost.is_due(after(4), Look::Now));
    assert!(lost.shown(after(4)).slow);
    assert!(lost.is_due(after(5), Look::Now));
}

#[test]
fn what_is_kept_is_bounded() {
    let mut kept = BTreeMap::new();
    kept.insert(Shelf::Mcps, Kept::default());
    for number in 0..60 {
        Shelves::make_room(&mut kept);
        kept.insert(Shelf::Skills(format!("someone/{number}")), Kept::default());
    }
    assert_eq!(kept.len(), 48);
    assert!(kept.contains_key(&Shelf::Mcps));
}

/// The fake with one skills repository that answers, whose tree is over the
/// two megabytes that used to be the limit.
fn with_plugins(fake: &mut crate::fake::FakeLosos) -> StoreList {
    let padding = "x".repeat(2 * 1024 * 1024);
    fake.store_responses.insert(
        "https://api.github.com/repos/openai/plugins/git/trees/main?recursive=1".into(),
        format!(
            r#"{{"tree":[{{"path":"{padding}","type":"tree"}},{{"path":"skills/changelog/SKILL.md","type":"blob"}}]}}"#
        ),
    );
    fake.store_responses.insert(
        "https://raw.githubusercontent.com/openai/plugins/main/skills/changelog/SKILL.md".into(),
        "---\nname: changelog\ndescription: Write the changelog.\n---\n".into(),
    );
    Catalogue::skills(fake, "", Look::Now)
}

#[test]
fn a_list_shows_what_loaded_and_names_what_did_not() {
    let mut fake = crate::fake::FakeLosos::new();
    let list = with_plugins(&mut fake);
    assert_eq!(list.kind, Some(StoreKind::Skill));
    assert_eq!(list.total, 1);
    assert_eq!(list.items[0].name, "changelog");
    assert_eq!(list.unread.len(), 5);
    assert!(!list.unread.iter().any(|name| name == "openai/plugins"));

    let services = Catalogue::services(&mut fake, Look::Now);
    assert_eq!(services.unread, ["Docker Hub"]);
    assert!(services.total >= 5, "the checked-in services stand in");
}

#[test]
fn every_repository_a_box_starts_with_can_be_asked() {
    for shelf in Shelf::default_skills() {
        assert!(
            super::super::parse_source_spec(shelf.source()).is_ok(),
            "{}",
            shelf.source()
        );
    }
}
