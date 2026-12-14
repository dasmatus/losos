//! The edge's own settings from the owner-signed settings file
//! (`losos_access::gateway::check::EdgeSettings`), applied over the
//! published image's defaults.
//!
//! The image passes every value as a `serve` flag, the same for every edge.
//! The owner's choices live in the signed settings file, which
//! `losos-gateway-measure` measures into PCR 15 at boot and copies to the
//! measured file. When `serve` starts, the measured values replace the
//! matching flags before they are parsed, so a box quoting PCR 15 sees
//! exactly the settings the edge runs with, and the image carries nothing
//! personal. A change is a new signed file and a reboot; nothing edits a
//! running edge.

use std::sync::OnceLock;

use losos_access::gateway::check::{EdgeSettings, MarketSettings, Settings};
use serde_json::{json, Value};

/// The flag values the image started `serve` with, before the measured
/// settings were applied: what `/manage` shows as each setting's default.
static IMAGE_DEFAULTS: OnceLock<Value> = OnceLock::new();

fn flag<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1).map(String::as_str))
}

/// Seconds from a `serve` duration flag (`500ms`, `15s`, `2m`, `1h` or bare
/// seconds), rounded down; `None` when it does not parse or overflows.
fn secs(raw: Option<&str>) -> Option<u64> {
    let raw = raw?.trim();
    if let Some(ms) = raw.strip_suffix("ms") {
        return ms.parse::<u64>().ok().map(|n| n / 1_000);
    }
    let (num, mul) = match raw.chars().last()? {
        's' => (&raw[..raw.len() - 1], 1),
        'm' => (&raw[..raw.len() - 1], 60),
        'h' => (&raw[..raw.len() - 1], 3_600),
        _ => (raw, 1),
    };
    num.parse::<u64>().ok().and_then(|n| n.checked_mul(mul))
}

/// The image's values, as `/manage` names them.
#[must_use]
pub fn defaults_from_args(args: &[String]) -> Value {
    let num = |f: &str| flag(args, f).and_then(|v| v.parse::<u64>().ok());
    json!({
        "heartbeat_ttl_secs": secs(flag(args, "--heartbeat-ttl")),
        "reconcile_interval_secs": secs(flag(args, "--reconcile-interval")),
        "market": {
            "fee_bps": num("--market-fee-bps"),
            "coin_fee_limit_bps": num("--market-coin-fee-limit"),
            "offline_refund_after_secs": secs(flag(args, "--market-offline-refund-after")),
            "currency": flag(args, "--market-currency"),
            "return_url": flag(args, "--market-return-url"),
            "direct_pay": args.iter().any(|a| a == "--market-direct-pay"),
        },
    })
}

/// Replace `name VALUE` in `args`, or add it.
fn set(args: &mut Vec<String>, name: &str, value: String) {
    if let Some(i) = args.iter().position(|a| a == name) {
        if i + 1 < args.len() {
            args[i + 1] = value;
            return;
        }
        args.truncate(i);
    }
    args.push(name.to_string());
    args.push(value);
}

/// The `serve` arguments with the measured settings applied, and the names
/// of the settings that came from the file. Market flags are only replaced
/// where the image runs the market (it passes `--market-fee-bps`): the
/// settings file cannot switch a feature the image left off.
#[must_use]
pub fn apply(mut args: Vec<String>, edge: &EdgeSettings) -> (Vec<String>, Vec<&'static str>) {
    let mut took = Vec::new();
    if let Some(v) = edge.heartbeat_ttl_secs {
        set(&mut args, "--heartbeat-ttl", format!("{v}s"));
        took.push("heartbeat_ttl_secs");
    }
    if let Some(v) = edge.reconcile_interval_secs {
        set(&mut args, "--reconcile-interval", format!("{v}s"));
        took.push("reconcile_interval_secs");
    }
    let market_on = args.iter().any(|a| a == "--market-fee-bps");
    let MarketSettings {
        fee_bps,
        coin_fee_limit_bps,
        offline_refund_after_secs,
        currency,
        return_url,
        direct_pay,
    } = &edge.market;
    if market_on {
        if let Some(v) = fee_bps {
            set(&mut args, "--market-fee-bps", v.to_string());
            took.push("market.fee_bps");
        }
        if let Some(v) = coin_fee_limit_bps {
            set(&mut args, "--market-coin-fee-limit", v.to_string());
            took.push("market.coin_fee_limit_bps");
        }
        if let Some(v) = offline_refund_after_secs {
            set(&mut args, "--market-offline-refund-after", format!("{v}s"));
            took.push("market.offline_refund_after_secs");
        }
        if let Some(v) = currency {
            set(&mut args, "--market-currency", v.clone());
            took.push("market.currency");
        }
        if let Some(v) = return_url {
            set(&mut args, "--market-return-url", v.clone());
            took.push("market.return_url");
        }
        if let Some(on) = direct_pay {
            args.retain(|a| a != "--market-direct-pay");
            if *on {
                args.push("--market-direct-pay".to_string());
            }
            took.push("market.direct_pay");
        }
    }
    (args, took)
}

/// The edge settings in a measured settings file, if it holds valid ones.
#[must_use]
pub fn measured(text: &str) -> Option<EdgeSettings> {
    let settings: Settings = serde_json::from_str(text).ok()?;
    settings.edge.validate().ok()?;
    Some(settings.edge)
}

/// For `serve`: remember the image's values, then apply the measured file's.
#[must_use]
pub fn for_serve(args: Vec<String>) -> Vec<String> {
    let _ = IMAGE_DEFAULTS.set(defaults_from_args(&args));
    let Some(file) = flag(&args, "--gateway-measured-file").map(str::to_string) else {
        return args;
    };
    let Some(edge) = std::fs::read_to_string(&file)
        .ok()
        .as_deref()
        .and_then(measured)
    else {
        return args;
    };
    let (args, took) = apply(args, &edge);
    if !took.is_empty() {
        tracing::info!(
            "edge settings from the measured file {file}: {}",
            took.join(", ")
        );
    }
    args
}

/// What `/manage` shows as the defaults: the image's values.
#[must_use]
pub fn image_defaults() -> Value {
    IMAGE_DEFAULTS.get().cloned().unwrap_or_else(|| json!({}))
}

/// A new settings file for the owner to sign: the measured one with its
/// passport and fees unchanged and `edge` replaced. Pretty JSON with a
/// trailing newline, as the settings command writes.
pub fn draft(measured_text: &str, edge: EdgeSettings) -> Result<String, String> {
    edge.validate()?;
    let mut settings: Settings = serde_json::from_str(measured_text)
        .map_err(|e| format!("the measured settings could not be read: {e}"))?;
    settings.edge = edge;
    let mut text = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    text.push('\n');
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &[&str]) -> Vec<String> {
        s.iter().map(|x| (*x).to_string()).collect()
    }

    const OLD: &str = r#"{"version":1,"passport":{"statement":"s","signature":"g","key":"k"},"fees":{"losos_bps":200,"owner_bps":200,"losos":{}}}"#;

    #[test]
    fn an_old_file_without_edge_settings_parses_and_keeps_its_shape() {
        let s: Settings = serde_json::from_str(OLD).unwrap();
        assert!(s.edge.is_empty());
        assert_eq!(
            serde_json::to_string(&s).unwrap(),
            OLD,
            "no edge key is written"
        );
        assert_eq!(measured(OLD), Some(EdgeSettings::default()));
    }

    #[test]
    fn unknown_or_bad_edge_values_are_refused() {
        let bad = |edge: &str| {
            let text = OLD.replace("}}}", &format!("}}}},\"edge\":{edge}}}"));
            measured(&text)
        };
        assert!(bad(r#"{"heartbeat_ttl_secs":120}"#).is_some());
        assert!(bad(r#"{"heartbeat_ttl_secs":1}"#).is_none(), "too short");
        assert!(bad(r#"{"colour":"red"}"#).is_none(), "unknown field");
        let e = |m: MarketSettings| {
            EdgeSettings {
                market: m,
                ..EdgeSettings::default()
            }
            .validate()
        };
        assert!(e(MarketSettings {
            fee_bps: Some(5000),
            ..Default::default()
        })
        .is_err());
        assert!(e(MarketSettings {
            currency: Some("EUR".into()),
            ..Default::default()
        })
        .is_err());
        assert!(e(MarketSettings {
            return_url: Some("http://x".into()),
            ..Default::default()
        })
        .is_err());
        assert!(e(MarketSettings {
            return_url: Some("https://shop.example/m".into()),
            currency: Some("eur".into()),
            ..Default::default()
        })
        .is_ok());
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
        let edge = EdgeSettings {
            heartbeat_ttl_secs: Some(300),
            market: MarketSettings {
                currency: Some("eur".into()),
                direct_pay: Some(true),
                ..Default::default()
            },
            ..Default::default()
        };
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
        let edge = EdgeSettings {
            reconcile_interval_secs: Some(30),
            ..Default::default()
        };
        let text = draft(OLD, edge.clone()).unwrap();
        assert!(text.ends_with('\n'));
        let s: Settings = serde_json::from_str(&text).unwrap();
        let old: Settings = serde_json::from_str(OLD).unwrap();
        assert_eq!((s.passport, s.fees, s.edge), (old.passport, old.fees, edge));
        let bad = EdgeSettings {
            reconcile_interval_secs: Some(1),
            ..Default::default()
        };
        assert!(draft(OLD, bad).is_err());
        assert!(draft("not json", EdgeSettings::default()).is_err());
    }
}
