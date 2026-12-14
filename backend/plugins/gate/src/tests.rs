//! The gate's answers for each tier, marker and malformed file.

use super::*;

const URL: &str = "LOSOS_EDGE_PATH_URL=https://edge.example\n";

fn env(extra: &str) -> String {
    format!("{URL}LOSOS_EDGE_PATH_TUNNEL=edge.example:2333\n{extra}")
}

#[test]
fn tertiary_and_primary_open() {
    for tier in ["tertiary", "primary"] {
        let got = gate(Some(&env(&format!("LOSOS_EDGE_PATH_TIER={tier}\n"))), false);
        assert!(got.open, "{tier}");
        assert_eq!(got.tier.map(Tier::as_str), Some(tier));
        assert_eq!(got.reason, None);
        assert_eq!(got.sentence(), None);
    }
}

#[test]
fn secondary_closes() {
    let got = gate(Some(&env("LOSOS_EDGE_PATH_TIER=secondary\n")), false);
    assert!(!got.open);
    assert_eq!(got.tier, Some(Tier::Secondary));
    assert_eq!(got.reason, Some(Reason::SecondaryPath));
}

#[test]
fn no_edge_closes() {
    assert_eq!(gate(None, false).reason, Some(Reason::NoEdge));
    assert_eq!(gate(Some(""), false).reason, Some(Reason::NoEdge));
    assert_eq!(
        gate(Some("LOSOS_EDGE_PATH_URL=\n"), false).reason,
        Some(Reason::NoEdge)
    );
}

#[test]
fn marker_wins_over_a_stale_path() {
    let got = gate(Some(&env("LOSOS_EDGE_PATH_TIER=tertiary\n")), true);
    assert!(!got.open);
    assert_eq!(got.reason, Some(Reason::NoEdge));
}

#[test]
fn unknown_tier_closes() {
    let got = gate(Some(&env("LOSOS_EDGE_PATH_TIER=quaternary\n")), false);
    assert_eq!(got.reason, Some(Reason::UnknownTier));
    assert_eq!(got.tier, None);
}

#[test]
fn missing_tier_follows_the_source() {
    let configured = gate(Some(&env("LOSOS_EDGE_PATH_SOURCE=configured\n")), false);
    assert_eq!(configured.tier, Some(Tier::Tertiary));
    assert!(configured.open);
    let lan = gate(Some(&env("LOSOS_EDGE_PATH_SOURCE=lan\n")), false);
    assert_eq!(lan.tier, Some(Tier::Secondary));
    assert!(!lan.open);
}

#[test]
fn view_is_the_page_shape() {
    let closed = serde_json::to_value(gate(None, true).view()).unwrap();
    assert_eq!(closed["open"], false);
    assert_eq!(closed["reason"], "noEdge");
    assert!(closed["message"]
        .as_str()
        .unwrap()
        .contains("official edge"));
    assert!(closed.get("tier").is_none());
    let open =
        serde_json::to_value(gate(Some(&env("LOSOS_EDGE_PATH_TIER=tertiary\n")), false).view())
            .unwrap();
    assert_eq!(open, serde_json::json!({"open": true, "tier": "tertiary"}));
}
