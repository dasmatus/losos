use super::*;
use losos_access::gateway::check::MarketSettings;

fn v(s: &[&str]) -> Vec<String> {
    s.iter().map(|x| (*x).to_string()).collect()
}

/// Settings an older edge measured.
enum Saved {
    Before,
}

impl Saved {
    fn text(&self) -> &'static str {
        match self {
            Self::Before => {
                r#"{"version":1,"passport":{"statement":"s","signature":"g","key":"k"},"fees":{"losos_bps":200,"owner_bps":200,"losos":{}}}"#
            }
        }
    }
}

#[test]
fn an_old_file_without_edge_settings_parses_and_keeps_its_shape() {
    let before = Saved::Before.text();
    let s: Settings = serde_json::from_str(before).unwrap();
    assert!(s.edge().is_empty());
    assert_eq!(
        serde_json::to_string(&s).unwrap(),
        before,
        "no edge key is written"
    );
    assert_eq!(measured(before), Some(EdgeSettings::default()));
}

#[test]
fn unknown_or_bad_edge_values_are_refused() {
    let before = Saved::Before.text();
    let bad = |edge: &str| {
        let text = before.replace("}}}", &format!("}}}},\"edge\":{edge}}}"));
        measured(&text)
    };
    assert!(bad(r#"{"heartbeat_ttl_secs":120}"#).is_some());
    assert!(bad(r#"{"heartbeat_ttl_secs":1}"#).is_none(), "too short");
    assert!(bad(r#"{"colour":"red"}"#).is_none(), "unknown field");
    let e = |m: MarketSettings| EdgeSettings::default().with_market(m).validate();
    assert!(e(MarketSettings::default().with_fee_bps(Some(5000))).is_err());
    assert!(e(MarketSettings::default().with_currency(Some("EUR".into()))).is_err());
    assert!(e(MarketSettings::default().with_currency(Some("usd".into()))).is_ok());
}

#[test]
fn apply_replaces_only_the_set_values_and_never_switches_the_market_on() {
    let args = v(&[
        "--heartbeat-ttl",
        "120s",
        "--market-fee-bps",
        "200",
        "--market-currency",
        "usd",
    ]);
    let edge = EdgeSettings::default()
        .with_heartbeat_ttl_secs(Some(300))
        .with_market(
            MarketSettings::default()
                .with_currency(Some("eur".into()))
                .with_direct_pay(Some(true)),
        );
    let (out, took) = apply(args, &edge);
    assert_eq!(flag(&out, "--heartbeat-ttl"), Some("300s"));
    assert_eq!(
        flag(&out, "--market-fee-bps"),
        Some("200"),
        "unset keeps the image's"
    );
    assert_eq!(flag(&out, "--market-currency"), Some("eur"));
    assert!(out.iter().any(|a| a == "--market-direct-pay"));
    assert_eq!(
        took,
        vec!["heartbeat_ttl_secs", "market.currency", "market.direct_pay"]
    );

    let (out, took) = apply(v(&["--heartbeat-ttl", "120s"]), &edge);
    assert!(!out.iter().any(|a| a.starts_with("--market")), "{out:?}");
    assert_eq!(took, vec!["heartbeat_ttl_secs"]);
}

#[test]
fn defaults_are_read_from_the_image_flags() {
    let d = defaults_from_args(&v(&["--heartbeat-ttl", "2m", "--market-fee-bps", "150"]));
    assert_eq!(d["heartbeat_ttl_secs"], 120);
    assert_eq!(d["market"]["fee_bps"], 150);
    assert_eq!(d["market"]["direct_pay"], false);
}

#[test]
fn a_draft_keeps_the_passport_and_fees_and_replaces_the_edge() {
    let before = Saved::Before.text();
    let edge = EdgeSettings::default().with_reconcile_interval_secs(Some(30));
    let text = draft(before, edge.clone()).unwrap();
    assert!(text.ends_with('\n'));
    let s: Settings = serde_json::from_str(&text).unwrap();
    let old: Settings = serde_json::from_str(before).unwrap();
    assert_eq!(
        (s.passport(), s.fees(), s.edge()),
        (old.passport(), old.fees(), &edge)
    );
    let bad = EdgeSettings::default().with_reconcile_interval_secs(Some(1));
    assert!(draft(before, bad).is_err());
    assert!(draft("not json", EdgeSettings::default()).is_err());
}
