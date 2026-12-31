//! A service that gets a Compose file of its own, and goes back.

use crate::StoreInstalled;
use serde_json::json;

#[test]
fn a_service_goes_back_to_the_port_the_store_gave_it() {
    let mut service: StoreInstalled = serde_json::from_value(json!({
        "id": "ins-1", "itemId": "service:web", "kind": "service", "name": "Web",
        "source": "losos", "publisher": "x", "installRef": "x", "target": "box",
        "installedAt": "", "values": { "port": 8080, "MODE": "a" },
    }))
    .unwrap();
    let before = service.clone();
    service.give_compose("one".into(), Some(8090), Some(30001));
    service.give_compose("two".into(), Some(8091), Some(30002));
    let record = serde_json::to_value(&service).unwrap();
    assert_eq!(
        record["compose"],
        json!({ "revision": "two", "storesPort": 8080 })
    );
    let values = json!({ "port": 8091, "frontPort": 30001, "MODE": "a" });
    assert_eq!(record["values"], values);
    service.give_compose("three".into(), None, None);
    assert_eq!(service.page_port(), None);
    service.take_compose();
    assert_eq!(service.page_port(), before.page_port());
    assert!(service.compose().is_none());
}
