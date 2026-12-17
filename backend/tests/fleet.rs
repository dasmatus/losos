//! Fleet's remit stops at Kubernetes-facing settings. These tests are the
//! allow-list a receiving management server runs before it accepts a bundle.

use losos_ctl::fleet::{check_bundle, FleetRefusal};
use serde_json::json;

fn bundle(values: &serde_json::Value) -> serde_json::Value {
    bundle_for(values, "office")
}

fn bundle_for(values: &serde_json::Value, cluster: &str) -> serde_json::Value {
    json!({
        "apiVersion": "fleet.cattle.io/v1alpha1",
        "kind": "GitRepo",
        "metadata": { "name": "federation-office" },
        "spec": {
            "targets": [{ "clusterName": cluster }],
            "values": values,
        }
    })
}

#[test]
fn a_storage_class_bundle_passes_the_allow_list() {
    let values = json!({
        "storageClass": {
            "numberOfReplicas": 2,
            "reclaimPolicy": "Retain"
        },
        "networkPolicy": { "defaultDenyIngress": true }
    });

    assert_eq!(check_bundle(&bundle(&values), &["office"]), Ok(()));
}

#[test]
fn a_bundle_that_writes_nixos_settings_is_refused() {
    let values = json!({
        "storageClass": { "numberOfReplicas": 2 },
        "nixos": { "overrides.nix": "losos.foo = true;" }
    });

    assert_eq!(
        check_bundle(&bundle(&values), &["office"]),
        Err(FleetRefusal::NixOs)
    );
}

#[test]
fn a_bundle_that_writes_a_people_file_is_refused() {
    let values = json!({
        "people": { "users.yml": { "eva": { "groups": ["losos-admins"] } } }
    });

    assert_eq!(
        check_bundle(&bundle(&values), &["office"]),
        Err(FleetRefusal::People)
    );
}

#[test]
fn a_bundle_for_another_cluster_is_refused() {
    let values = json!({ "scheduler": { "spread": true } });

    assert_eq!(
        check_bundle(&bundle_for(&values, "elsewhere"), &["office"]),
        Err(FleetRefusal::Cluster)
    );
}

#[test]
fn an_unlisted_kubernetes_setting_is_refused() {
    let values = json!({ "password": "not-a-kubernetes-setting" });

    assert_eq!(
        check_bundle(&bundle(&values), &["office"]),
        Err(FleetRefusal::Key)
    );
}
