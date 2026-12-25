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
pub(crate) fn draft(measured_text: &str, edge: EdgeSettings) -> Result<String, String> {
    edge.validate()?;
    let mut settings: Settings = serde_json::from_str(measured_text)
        .map_err(|e| format!("the measured settings could not be read: {e}"))?;
    settings.edge = edge;
    let mut text = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    text.push('\n');
    Ok(text)
}

#[cfg(test)]
mod tests;
