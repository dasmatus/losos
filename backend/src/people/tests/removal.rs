//! Who may be removed, and what a change of access keeps.

use super::*;

#[test]
fn people_are_listed_without_their_password() {
    let (_d, p) = people();
    let s = a_password();
    p.add("matus", "Matus", "m@x.local", &s, &[ADMINS, OWNER])
        .unwrap();
    p.add("eva", "Eva", "", &s, &[VIEWERS]).unwrap();
    let all = p.list().unwrap();
    assert_eq!(
        all.iter().map(|l| l.name().as_str()).collect::<Vec<_>>(),
        ["eva", "matus"]
    );
    assert_eq!(*all[0].display_name(), "Eva");
    let json = serde_json::to_string(&all).unwrap();
    assert!(!json.contains("argon2"), "{json}");
    assert!(json.contains("\"displayName\":\"Eva\""), "{json}");
}

#[test]
fn a_removed_person_can_no_longer_sign_in() {
    let (_d, p) = people();
    let s = a_password();
    p.add("matus", "", "", &s, &[ADMINS, OWNER]).unwrap();
    p.add("eva", "", "", &s, &[VIEWERS]).unwrap();
    p.remove("eva", Some("matus")).unwrap();
    assert!(p.get("eva").unwrap().is_none());
    assert_eq!(
        refusal(p.remove("eva", Some("matus")).unwrap_err()),
        Refused::Unknown("eva".into())
    );
}

#[test]
fn nobody_removes_themselves_the_owner_or_the_last_administrator() {
    let (_d, p) = people();
    let s = a_password();
    p.add("matus", "", "", &s, &[ADMINS, OWNER]).unwrap();
    p.add("eva", "", "", &s, &[ADMINS]).unwrap();
    assert_eq!(
        refusal(p.remove("eva", Some("eva")).unwrap_err()),
        Refused::Yourself
    );
    assert_eq!(
        refusal(p.remove("matus", Some("eva")).unwrap_err()),
        Refused::Owner("matus".into())
    );
    // The spare key is nobody in particular, and the owner still stays.
    assert_eq!(
        refusal(p.remove("matus", None).unwrap_err()),
        Refused::Owner("matus".into())
    );
    // A box whose only administrator is not the owner (a people file
    // written by hand) keeps them too.
    let (_d2, q) = people();
    q.add("solo", "", "", &s, &[ADMINS]).unwrap();
    q.add("lea", "", "", &s, &[]).unwrap();
    assert_eq!(
        refusal(q.remove("solo", Some("lea")).unwrap_err()),
        Refused::LastAdmin
    );
    assert!(q.get("solo").unwrap().is_some(), "a refused removal wrote");
}

#[test]
fn marks_follow_the_map_survive_a_change_of_access_and_write_only_on_change() {
    let (_d, p) = people();
    let s = a_password();
    p.add("matus", "", "", &s, &[ADMINS, OWNER]).unwrap();
    p.add("eva", "", "", &s, &["losos-backup"]).unwrap();
    let mut marks = BTreeMap::new();
    marks.insert("eva".to_string(), vec![TWO_FACTOR, LOCKED]);
    assert!(p.set_marks(&marks).unwrap());
    assert!(
        !p.set_marks(&marks).unwrap(),
        "nothing changed, nothing written"
    );
    let eva = p.get("eva").unwrap().unwrap();
    assert_eq!(*eva.groups(), ["losos-backup", TWO_FACTOR, LOCKED]);
    p.set_access("eva", &["losos-storage".to_string()], Some("matus"))
        .unwrap();
    let eva = p.get("eva").unwrap().unwrap();
    assert_eq!(*eva.groups(), [TWO_FACTOR, LOCKED, "losos-storage"]);
    marks.insert("eva".to_string(), vec![TWO_FACTOR]);
    assert!(p.set_marks(&marks).unwrap());
    assert_eq!(
        *p.get("eva").unwrap().unwrap().groups(),
        ["losos-storage", TWO_FACTOR]
    );
    assert_eq!(*p.get("matus").unwrap().unwrap().groups(), [ADMINS, OWNER]);
}
