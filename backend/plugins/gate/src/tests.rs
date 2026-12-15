//! The gate's rules, one case per reason and tier.
use super::*;
use std::{format, string::String};

/// An edge path file with a URL and a tunnel, plus `extra` lines.
struct PathFile(String);

impl PathFile {
    fn with(extra: &str) -> Self {
        Self(format!(
            "LOSOS_EDGE_PATH_URL=https://edge.example\nLOSOS_EDGE_PATH_TUNNEL=edge.example:2333\n{extra}"
        ))
    }

    fn decide(&self, no_edge_marker: bool) -> Gate {
        Gate::decide(Some(&self.0), no_edge_marker)
    }
}

#[test]
fn tertiary_and_primary_open() {
    for tier in ["tertiary", "primary"] {
        let got = PathFile::with(&format!("LOSOS_EDGE_PATH_TIER={tier}\n")).decide(false);
        assert!(got.open, "{tier}");
        assert_eq!(got.tier.map(Tier::as_str), Some(tier));
        assert_eq!(got.reason, None);
        assert_eq!(got.sentence(), None);
    }
}

#[test]
fn secondary_closes() {
    let got = PathFile::with("LOSOS_EDGE_PATH_TIER=secondary\n").decide(false);
    assert!(!got.open);
    assert_eq!(got.tier, Some(Tier::Secondary));
    assert_eq!(got.reason, Some(Reason::SecondaryPath));
}

#[test]
fn no_edge_closes() {
    assert_eq!(Gate::decide(None, false).reason, Some(Reason::NoEdge));
    assert_eq!(Gate::decide(Some(""), false).reason, Some(Reason::NoEdge));
    let empty_url = Gate::decide(Some("LOSOS_EDGE_PATH_URL=\n"), false);
    assert_eq!(empty_url.reason, Some(Reason::NoEdge));
}

#[test]
fn marker_wins_over_a_stale_path() {
    let got = PathFile::with("LOSOS_EDGE_PATH_TIER=tertiary\n").decide(true);
    assert!(!got.open);
    assert_eq!(got.reason, Some(Reason::NoEdge));
}

#[test]
fn unknown_tier_closes() {
    let got = PathFile::with("LOSOS_EDGE_PATH_TIER=quaternary\n").decide(false);
    assert_eq!(got.reason, Some(Reason::UnknownTier));
    assert_eq!(got.tier, None);
}

#[test]
fn missing_tier_follows_the_source() {
    let configured = PathFile::with("LOSOS_EDGE_PATH_SOURCE=configured\n").decide(false);
    assert_eq!(configured.tier, Some(Tier::Tertiary));
    assert!(configured.open);
    let lan = PathFile::with("LOSOS_EDGE_PATH_SOURCE=lan\n").decide(false);
    assert_eq!(lan.tier, Some(Tier::Secondary));
    assert!(!lan.open);
}

#[test]
fn view_is_the_page_shape() {
    let closed = serde_json::to_value(Gate::decide(None, true).view()).unwrap();
    assert_eq!(closed["open"], false);
    assert_eq!(closed["reason"], "noEdge");
    assert!(closed["message"]
        .as_str()
        .unwrap()
        .contains("official edge"));
    assert!(closed.get("tier").is_none());
    let tertiary = PathFile::with("LOSOS_EDGE_PATH_TIER=tertiary\n").decide(false);
    let open = serde_json::to_value(tertiary.view()).unwrap();
    assert_eq!(open, serde_json::json!({"open": true, "tier": "tertiary"}));
}

#[test]
fn run_files_sit_in_the_run_dir() {
    for file in [RunFile::EdgePath, RunFile::NoEdge] {
        assert!(file.path().starts_with(RunFile::Dir.path()));
    }
}
