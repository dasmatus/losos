//! The line Fleet may not cross.
//!
//! A Fleet bundle can carry Kubernetes-facing settings from another site. It
//! cannot write NixOS settings or the people file: those stay with the box's
//! configuration mirror and the signed assertions in [`crate::vouched`].
//! [`check_bundle`] is the allow-list a receiving management server runs
//! before it accepts a `GitRepo`.

use serde_json::Value;

/// Settings a Fleet bundle may carry. Everything else is refused.
const ALLOWED_VALUES: [&str; 3] = ["storageClass", "networkPolicy", "scheduler"];

/// Why a bundle was not accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FleetRefusal {
    Format,
    Cluster,
    NixOs,
    People,
    Key,
}

/// Check a `GitRepo` against the clusters and keys this box allows.
/// # Errors
/// When the repository names a cluster or a key this box does not allow.
pub fn check_bundle(bundle: &Value, allowed_clusters: &[&str]) -> Result<(), FleetRefusal> {
    if bundle.get("apiVersion").and_then(Value::as_str) != Some("fleet.cattle.io/v1alpha1")
        || bundle.get("kind").and_then(Value::as_str) != Some("GitRepo")
    {
        return Err(FleetRefusal::Format);
    }
    let spec = bundle.get("spec").ok_or(FleetRefusal::Format)?;
    let targets = spec
        .get("targets")
        .and_then(Value::as_array)
        .ok_or(FleetRefusal::Format)?;
    if targets.is_empty() {
        return Err(FleetRefusal::Format);
    }
    for target in targets {
        let cluster = target
            .get("clusterName")
            .and_then(Value::as_str)
            .ok_or(FleetRefusal::Format)?;
        if !allowed_clusters.contains(&cluster) {
            return Err(FleetRefusal::Cluster);
        }
    }
    let values = spec
        .get("values")
        .and_then(Value::as_object)
        .ok_or(FleetRefusal::Format)?;
    for key in values.keys() {
        match key.as_str() {
            "nixos" => return Err(FleetRefusal::NixOs),
            "people" => return Err(FleetRefusal::People),
            k if ALLOWED_VALUES.contains(&k) => {}
            _ => return Err(FleetRefusal::Key),
        }
    }
    Ok(())
}
