use super::*;

fn place(url: &str) -> Place {
    Place::new(url.into(), Some("ab".into()))
}

#[test]
fn work_for_a_box_left_behind_changes_nothing() {
    let desk = Desk::default();
    let first = desk.begin(Some(place("https://a.local")));
    assert!(desk.change(first, |v| v.name = Some("eva".into())));
    let second = desk.begin(Some(place("https://b.local")));
    assert!(!desk.change(first, |v| v.name = Some("eva".into())));
    assert_eq!(desk.view().name, None);
    assert_eq!(desk.place(), Some((place("https://b.local"), second)));
    desk.begin(None);
    assert_eq!(desk.place(), None);
}

#[test]
fn one_setup_runs_at_a_time() {
    let desk = Desk::default();
    let visit = desk.begin(Some(place("https://a.local")));
    assert!(desk.claim(visit, Vec::new()));
    assert!(!desk.claim(visit, Vec::new()));
    desk.change(visit, |v| v.running = false);
    assert!(desk.claim(visit, Vec::new()));
    assert!(!desk.claim(visit + 1, Vec::new()));
}

#[test]
fn the_page_sees_no_certificate_and_camel_case_names() {
    let desk = Desk::default();
    desk.begin(Some(place("https://a.local")));
    let seen = serde_json::to_value(desk.view()).unwrap();
    assert_eq!(seen["url"], "https://a.local");
    assert!(seen.get("pin").is_none());
    assert_eq!(serde_json::to_value(Part::Agents).unwrap(), "agents");
    assert_eq!(serde_json::to_value(Stage::Waiting).unwrap(), "waiting");
}

#[test]
fn only_a_start_goes_straight_to_the_last_box() {
    let desk = Desk::default();
    let straight = || desk.start(|| Some("https://a.local".into())).straight;
    assert_eq!(straight().as_deref(), Some("https://a.local"));
    assert_eq!(desk.start(|| None).straight, None);
    desk.begin(Some(place("https://a.local")));
    assert_eq!(straight(), None, "back from a box");
    desk.choose();
    assert_eq!(straight(), None, "Switch box");
    desk.begin(Some(place("https://b.local")));
    desk.begin(None);
    assert!(straight().is_some(), "a new window after the tray");
}
