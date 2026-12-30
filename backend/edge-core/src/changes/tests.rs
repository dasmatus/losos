use super::{Change, Changes, GatewayAdmin, What};
use alloc::string::ToString;

struct Office;

impl Office {
    fn set(at: u64) -> Change {
        let what = What::Option {
            name: "chat.enable".into(),
            value: Some("true".into()),
        };
        let gateway = "http://192.168.1.2:8080".into();
        Change::new(at, gateway, GatewayAdmin::named("eva"), what)
    }
}

#[test]
fn the_newest_entries_stay_and_come_first() {
    let mut log = Changes::default();
    log.add((0..600).map(Office::set));
    assert_eq!(log.newest().count(), 500);
    assert_eq!(log.newest().next(), Some(&Office::set(599)));
    assert_eq!(log.newest().last(), Some(&Office::set(100)));
}

#[test]
fn an_entry_is_flat_json() {
    let mut log = Changes::default();
    log.add([Office::set(7)]);
    let text = serde_json::to_string(&log).unwrap();
    assert_eq!(
        text,
        r#"{"changes":[{"at":7,"gateway":"http://192.168.1.2:8080","by":"eva","kind":"option","name":"chat.enable","value":"true"}]}"#
    );
    assert_eq!(serde_json::from_str::<Changes>(&text).unwrap(), log);
}

#[test]
fn only_a_name_a_gateway_gives_out_is_taken() {
    assert_eq!(
        GatewayAdmin::named("manage-key").unwrap().as_str(),
        "manage-key"
    );
    for odd in ["", "Eva", "eva\n", "<b>", &"a".repeat(33).to_string()] {
        assert_eq!(GatewayAdmin::named(odd), None, "{odd:?}");
    }
}
