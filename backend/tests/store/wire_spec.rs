//! The wire spec and the access map name every store route.

use super::*;

#[test]
fn the_wire_spec_and_access_map_name_every_store_route() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let schema: Value =
        serde_json::from_slice(&std::fs::read(root.join("schema.json")).unwrap()).unwrap();
    let routes = schema["http"]["routes"].as_object().unwrap();
    for route in [
        "GET /api/store/mcps",
        "GET /api/store/services",
        "GET /api/store/skills",
        "GET /api/store/installed",
        "POST /api/store/install",
        "DELETE /api/store/installed/{id}",
        "GET /api/store/installed/{id}/compose",
        "POST /api/store/installed/{id}/compose",
        "DELETE /api/store/installed/{id}/compose",
        "POST /api/store/installed/{id}/check",
        "POST /api/store/share",
        "GET /api/store/share/{token}",
        "GET /api/store/shares",
        "DELETE /api/store/share/{token}",
    ] {
        assert!(
            routes.contains_key(route),
            "{route} is missing from schema.json"
        );
    }
    for def in [
        "storeItem",
        "storeList",
        "storeInstallRequest",
        "storeInstalled",
        "storeShare",
        "storeStateFile",
    ] {
        assert!(schema["$defs"].get(def).is_some(), "{def} is missing");
    }

    let sections: Value =
        serde_json::from_slice(&std::fs::read(root.join("sections.json")).unwrap()).unwrap();
    let access = sections["routes"].as_object().unwrap();
    assert_eq!(access["GET /api/store/mcps"], "signed-in");
    assert_eq!(access["GET /api/store/skills"], "signed-in");
    assert_eq!(access["GET /api/store/installed"], "signed-in");
    assert_eq!(access["POST /api/store/install"], "signed-in");
    assert_eq!(access["DELETE /api/store/installed/{id}"], "signed-in");
    assert_eq!(access["GET /api/store/services"], "admin");
    for of_a_service in [
        "GET /api/store/installed/{id}/compose",
        "POST /api/store/installed/{id}/compose",
        "DELETE /api/store/installed/{id}/compose",
        "POST /api/store/installed/{id}/check",
    ] {
        assert_eq!(access[of_a_service], "admin", "{of_a_service}");
    }
    assert_eq!(access["POST /api/store/share"], "admin");
    assert_eq!(access["GET /api/store/shares"], "signed-in");
    assert_eq!(access["DELETE /api/store/share/{token}"], "admin");
}
