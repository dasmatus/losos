//! What an Apply may turn on without an edge.

use alloc::string::ToString as _;
use alloc::vec::Vec;

use losos_edge_path::{Edge, EdgeStatus, Source, Tier};
use losos_state_core::model::{Settings, Switch};

use crate::Gate;

fn settings(sharing: bool, cluster: bool) -> Settings {
    Settings {
        sharing_my_storage: sharing.into(),
        cluster_enable: cluster.into(),
        ..Settings::default()
    }
}

fn locally(on: bool) -> Settings {
    Settings {
        sharing_locally: on.into(),
        ..Settings::default()
    }
}

fn edge_of(tier: Tier) -> Edge {
    Edge {
        name: "gw".into(),
        url: "http://gw.local:8443".into(),
        source: Source::Lan,
        official: false,
        gateway: None,
        tunnel: Some("gw.local:2333".into()),
        on_network: true,
        tier,
        cluster: None,
        member: None,
        official_cluster: None,
        latency_ms: None,
        version: None,
    }
}

#[test]
fn the_edgeless_gate_refuses_turning_on_and_never_off() {
    // Settings::default() mirrors the committed overrides.nix, so say
    // every switch the gate reads.
    let off = Settings {
        sharing_my_storage: false.into(),
        cluster_enable: false.into(),
        sharing_locally: false.into(),
        ..Settings::default()
    };
    let share = Settings {
        sharing_my_storage: true.into(),
        ..off.clone()
    };
    let cluster = Settings {
        cluster_enable: true.into(),
        ..off.clone()
    };
    let local = Settings {
        sharing_locally: true.into(),
        ..off.clone()
    };
    let proxy = Settings {
        proxy_enable: Switch::On,
        ..off.clone()
    };
    let lend = Settings {
        lend_enable: true.into(),
        ..off.clone()
    };
    let compute = Settings {
        share_compute: Switch::On,
        ..off.clone()
    };
    assert_eq!(
        Gate::edgeless(&off, &share, true).unwrap_err().setting,
        "losos.sharingMyStorage"
    );
    assert!(Gate::edgeless(&off, &cluster, true).is_ok());
    assert!(Gate::edgeless(&off, &compute, true).is_ok());
    assert_eq!(
        Gate::edgeless(&off, &local, true).unwrap_err().setting,
        "losos.sharingLocally"
    );
    assert_eq!(
        Gate::edgeless(&off, &proxy, true).unwrap_err().setting,
        "losos.edgeGateway.tunnel.enable"
    );
    assert_eq!(
        Gate::edgeless(&off, &lend, true).unwrap_err().setting,
        "losos.inference.lend.enable"
    );
    assert!(Gate::edgeless(&share, &off, true).is_ok());
    assert!(Gate::edgeless(&off, &off, true).is_ok());
    assert!(Gate::edgeless(&off, &share, false).is_ok());
    let msg = Gate::edgeless(&off, &share, true).unwrap_err().to_string();
    assert!(msg.contains("without an edge"), "{msg}");
}

#[test]
fn sharing_locally_needs_a_local_gateway_not_any_edge() {
    let none = EdgeStatus::found(Vec::new(), true, None);
    let official = EdgeStatus::found(vec![edge_of(Tier::Tertiary)], true, None);
    let gateway = EdgeStatus::found(vec![edge_of(Tier::Secondary)], true, None);
    assert!(!none.local_gateway());
    assert!(!official.local_gateway());
    assert!(gateway.local_gateway());
    assert_eq!(official.to_json()["localGateway"], false);
    assert_eq!(gateway.to_json()["localGateway"], true);

    let err = Gate::local(&locally(false), &locally(true), &none).unwrap_err();
    assert!(err
        .to_string()
        .contains("no local edge gateway is reachable"));
    // An official edge answers, and it is not enough.
    assert!(Gate::local(&locally(false), &locally(true), &official).is_err());
    assert!(Gate::local(&locally(false), &locally(true), &gateway).is_ok());
    // Already on, or being turned off, passes whatever answers.
    assert!(Gate::local(&locally(true), &locally(true), &none).is_ok());
    assert!(Gate::local(&locally(true), &locally(false), &none).is_ok());
    // The other kind of sharing is not this gate's business.
    assert!(Gate::local(&settings(false, false), &settings(true, false), &none).is_ok());
}

#[test]
fn the_gate_refuses_turning_sharing_on_without_an_edge() {
    let none = EdgeStatus::found(Vec::new(), true, None);
    let err = Gate::sharing(&settings(false, false), &settings(true, false), &none).unwrap_err();
    assert_eq!(err.setting, "losos.sharingMyStorage");
    assert!(err.to_string().contains("Local use keeps working"));
    assert!(Gate::sharing(&settings(false, false), &settings(false, true), &none).is_ok());
}

#[test]
fn the_gate_lets_an_unrelated_change_through_while_sharing_stays_on() {
    let none = EdgeStatus::found(Vec::new(), true, None);
    // Already on: not being turned on, so not refused.
    assert!(Gate::sharing(&settings(true, true), &settings(true, true), &none).is_ok());
    // Turning off is always allowed.
    assert!(Gate::sharing(&settings(true, true), &settings(false, false), &none).is_ok());
}

#[test]
fn the_gate_opens_when_an_edge_answers() {
    let some = EdgeStatus::found(
        vec![Edge {
            name: "edge".into(),
            url: "http://edge.local:8443".into(),
            source: Source::Lan,
            official: false,
            gateway: None,
            tunnel: Some("edge.local:2333".into()),
            on_network: true,
            tier: Tier::Secondary,
            cluster: None,
            member: None,
            official_cluster: None,
            latency_ms: None,
            version: None,
        }],
        true,
        None,
    );
    assert!(Gate::sharing(&settings(false, false), &settings(true, true), &some).is_ok());
}
