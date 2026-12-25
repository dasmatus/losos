use super::super::scripted::Scripted;
use super::{Duration, Owner, Owners};
use serde_json::json;

fn eva() -> Owner {
    Owner {
        user_id: "@eva:mattbox.local".into(),
        device_id: "DEV1".into(),
    }
}

#[test]
fn an_owner_is_remembered_for_five_minutes() {
    let mut owners = Owners::default();
    owners.remember([1; 32], eva(), Duration::from_secs(10));
    let recall = |secs| owners.recall(&[1; 32], Duration::from_secs(secs));
    assert_eq!(recall(309), Some(eva()));
    assert_eq!(recall(310), None);
    assert_eq!(owners.recall(&[2; 32], Duration::from_secs(10)), None);
}

#[test]
fn a_full_table_keeps_what_is_fresh() {
    let mut owners = Owners::default();
    let key = |slot: u16| {
        let mut key = [0; 32];
        key[..2].copy_from_slice(&slot.to_be_bytes());
        key
    };
    owners.remember(key(0), eva(), Duration::ZERO);
    let later = Duration::from_secs(300);
    for slot in 1..=1024 {
        owners.remember(key(slot), eva(), later);
    }
    assert_eq!(owners.0.len(), 1024);
    owners.remember(key(2000), eva(), later);
    assert_eq!(owners.0.len(), 1);
}

#[test]
fn the_homeserver_says_whose_a_token_is() {
    let hs = Scripted::always(json!({ "user_id": "@eva:mattbox.local", "device_id": "DEV1" }));
    let owner = Owner::ask(&hs, "as-token").unwrap().unwrap();
    assert_eq!(owner, eva());
    assert_eq!(owner.name_on("mattbox.local"), Some("eva"));
    assert_eq!(owner.name_on("other.local"), None);
    let unknown = Scripted::refusing(401, "M_UNKNOWN_TOKEN");
    assert_eq!(Owner::ask(&unknown, "as-token").unwrap(), None);
}
