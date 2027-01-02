//! What an app's named volumes may ask for.

use super::*;

fn with_volume(volume: &Value) -> Result<Project, Refusal> {
    compose(json!({
        "services": { "db": { "image": "postgres", "volumes": ["data:/var/lib/postgresql/data"] } },
        "volumes": { "data": volume },
    }))
}

#[test]
fn a_volume_of_the_pool_is_the_folder_any_other_volume_is() {
    let plain = with_volume(&json!({})).unwrap();
    for volume in [
        json!(null),
        json!({ "driver": "losos" }),
        json!({ "driver": "local" }),
        json!({ "driver": "losos", "driver_opts": {} }),
        json!({ "driver": "losos", "external": false }),
    ] {
        let asked = with_volume(&volume).unwrap();
        assert_eq!(asked.compose(), plain.compose(), "{volume}");
    }
}

#[test]
fn the_box_chooses_the_size_and_the_copies() {
    let refusal = with_volume(&json!({ "driver": "losos", "driver_opts": { "size": "20G" } }));
    let refusal = refusal.unwrap_err();
    assert!(
        refusal.value().contains("Take driver_opts out"),
        "{refusal}"
    );
}

#[test]
fn a_volume_from_outside_the_app_is_refused() {
    for volume in [
        json!({ "driver": "nfs" }),
        json!({ "driver": "losos", "external": true }),
        json!({ "driver": "local", "driver_opts": { "type": "none", "o": "bind", "device": "/etc" } }),
        json!({ "driver_opts": { "device": "/etc" } }),
    ] {
        let refusal = with_volume(&volume).unwrap_err();
        assert!(
            refusal.value().contains("outside the app"),
            "{volume}: {refusal}"
        );
    }
}
