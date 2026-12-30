//! The port a store service's page gets on the LAN, when it is installed
//! and for the ones an older build installed without any.

use losos_ctl::fake::FakeLosos;
use losos_ctl::losos::Losos;
use losos_ctl::store::{self, InstallRequest, Pages, StoreInstalled};
use serde_json::{json, Value};

fn install(fake: &mut FakeLosos, item: &str, values: &Value) -> anyhow::Result<StoreInstalled> {
    let doc = json!({ "itemId": item, "target": "box", "values": values });
    let request = InstallRequest::parse(&doc).map_err(anyhow::Error::new)?;
    store::cmd_install(fake, &request, true)
}

fn port(record: &StoreInstalled, key: &str) -> Option<u64> {
    record.values().as_ref()?[key].as_u64()
}

/// As an older build kept it: no port at all.
fn bare(fake: &mut FakeLosos) {
    let mut state = fake.load_store().unwrap();
    for record in state.installed_mut() {
        record.set_values(Some(json!({ "release": "old" })));
    }
    fake.save_store(&state).unwrap();
}

#[test]
fn an_installed_service_has_an_address_nothing_else_has() {
    let mut fake = FakeLosos::new();
    let values = json!({ "release": "media" });
    let first = install(&mut fake, "service:dockerhub:jellyfin:jellyfin", &values).unwrap();
    let second = {
        let asked = json!({ "port": 13_150 });
        install(&mut fake, "service:ghcr.io:advplyr:audiobookshelf", &asked).unwrap()
    };
    assert_eq!(port(&first, "port"), Some(8096));
    let (one, two) = (port(&first, "frontPort"), port(&second, "frontPort"));
    assert!(
        one.is_some() && two.is_some() && one != two,
        "{one:?} {two:?}"
    );
    assert_eq!(first.values().as_ref().unwrap()["release"], "media");
    let again = install(&mut fake, "service:dockerhub:jellyfin:jellyfin", &values).unwrap_err();
    assert!(again.to_string().contains("8096"), "{again}");
    assert_eq!(fake.store().installed().len(), 2);
}

#[test]
fn a_database_has_no_address() {
    let mut fake = FakeLosos::new();
    let record = install(&mut fake, "service:dockerhub:postgres", &Value::Null).unwrap();
    assert_eq!(record.ports().count(), 0);
}

#[test]
fn a_service_from_an_older_build_gets_its_address_once() {
    let mut fake = FakeLosos::new();
    install(
        &mut fake,
        "service:dockerhub:jellyfin:jellyfin",
        &Value::Null,
    )
    .unwrap();
    bare(&mut fake);
    Pages::catch_up(&mut fake).unwrap();
    let kept = fake.store().installed()[0].clone();
    assert!(port(&kept, "frontPort").is_some());
    assert_eq!(kept.values().as_ref().unwrap()["release"], "old");
    Pages::catch_up(&mut fake).unwrap();
    assert_eq!(fake.store().installed()[0].values(), kept.values());
}
