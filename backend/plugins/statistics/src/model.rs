//! What Traefik counted, made into what the Statistics page draws.
//!
//! Traefik's counters only grow, from the moment it started. A sample is all
//! of them at one moment ([`Snapshot`]); the plugin keeps one a minute for
//! the last hour ([`Ring`]) and draws each minute as the difference between
//! two. A counter that went down means Traefik restarted, and the newer
//! value is then the whole minute.
//!
//! Only the apps' LAN ports count: the `port-*` entrypoints and the `app-*`
//! routers (`modules/apps/`, `backend/src/compose.rs`). The `traefik`
//! entrypoint, where this plugin itself reads the metrics, is left out.

use crate::prom::Sample;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

/// The last hour: 61 samples make 60 minutes.
pub const KEEP: usize = 61;

/// Counters of one router, or of every app port together.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Counters {
    /// Answers by class, 1xx to 5xx.
    pub codes: [f64; 5],
    pub bytes_in: f64,
    pub bytes_out: f64,
    /// Answer times as Prometheus keeps them: requests at or under each
    /// bound, the bound as Traefik wrote it (`0.1`, `+Inf`).
    pub buckets: BTreeMap<String, f64>,
}

fn grown(now: f64, before: f64) -> f64 {
    if now >= before {
        now - before
    } else {
        now
    }
}

impl Counters {
    /// A whole, non-negative `value` as `u64`, as `as` would: NaN is 0, and
    /// anything past `u64::MAX` (infinity too) is `u64::MAX`.
    fn integer(value: f64) -> u64 {
        if value.is_nan() || value <= 0.0 {
            return 0;
        }
        format!("{:.0}", value.trunc()).parse().unwrap_or(u64::MAX)
    }

    #[must_use]
    pub fn requests(&self) -> f64 {
        self.codes.iter().sum()
    }

    /// What was added since `before`.
    #[must_use]
    pub fn since(&self, before: &Counters) -> Counters {
        let mut codes = [0.0; 5];
        for (i, c) in codes.iter_mut().enumerate() {
            *c = grown(self.codes[i], before.codes[i]);
        }
        Counters {
            codes,
            bytes_in: grown(self.bytes_in, before.bytes_in),
            bytes_out: grown(self.bytes_out, before.bytes_out),
            buckets: self
                .buckets
                .iter()
                .map(|(le, n)| {
                    (
                        le.clone(),
                        grown(*n, before.buckets.get(le).copied().unwrap_or(0.0)),
                    )
                })
                .collect(),
        }
    }

    /// The 95th percentile answer time in milliseconds, read off the
    /// buckets the way Prometheus' `histogram_quantile` does: linearly
    /// inside the bucket the rank falls in. None with no requests.
    #[must_use]
    pub fn p95_ms(&self) -> Option<f64> {
        let mut bounds: Vec<(f64, f64)> = self
            .buckets
            .iter()
            .filter_map(|(le, n)| {
                let le = if le == "+Inf" {
                    f64::INFINITY
                } else {
                    le.parse().ok()?
                };
                Some((le, *n))
            })
            .collect();
        bounds.sort_by(|a, b| a.0.total_cmp(&b.0));
        let total = bounds.last()?.1;
        if total <= 0.0 {
            return None;
        }
        let rank = 0.95 * total;
        let (mut lower, mut below) = (0.0_f64, 0.0_f64);
        for (le, count) in bounds {
            if count >= rank {
                if le.is_infinite() {
                    // Slower than every bound: the last bound is all that is known.
                    return Some((lower * 1000.0).round());
                }
                let inside = count - below;
                let share = if inside > 0.0 {
                    (rank - below) / inside
                } else {
                    1.0
                };
                return Some(((lower + (le - lower) * share) * 1000.0).round());
            }
            lower = le;
            below = count;
        }
        None
    }
}

/// Every counter at one moment.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    /// Seconds since the epoch.
    pub at: u64,
    /// When Traefik started, seconds since the epoch.
    pub started: Option<u64>,
    /// Every app port together.
    pub total: Counters,
    /// By app, its name without `app-` and the provider.
    pub apps: BTreeMap<String, Counters>,
    pub open_connections: f64,
}

/// The app a router serves: `app-notes@docker` is `notes`.
#[must_use]
pub fn app_of(router: &str) -> Option<&str> {
    let bare = router.split('@').next().unwrap_or(router);
    bare.strip_prefix("app-").filter(|n| !n.is_empty())
}

fn class(code: &str) -> Option<usize> {
    let first = code.chars().next()?.to_digit(10)?;
    (1..=5).contains(&first).then(|| first as usize - 1)
}

fn add(c: &mut Counters, s: &Sample, kind: &str) {
    match kind {
        "requests_total" => {
            if let Some(i) = class(s.label("code")) {
                c.codes[i] += s.value;
            }
        }
        "requests_bytes_total" => c.bytes_in += s.value,
        "responses_bytes_total" => c.bytes_out += s.value,
        "request_duration_seconds_bucket" => {
            *c.buckets.entry(s.label("le").to_string()).or_insert(0.0) += s.value;
        }
        _ => {}
    }
}

/// The counters Traefik wrote at `at`.
#[must_use]
pub fn snapshot(samples: &[Sample], at: u64) -> Snapshot {
    let mut snap = Snapshot {
        at,
        ..Snapshot::default()
    };
    for s in samples {
        if s.name == "process_start_time_seconds" && s.value.is_finite() && s.value > 0.0 {
            snap.started = Some(Counters::integer(s.value));
        } else if let Some(kind) = s.name.strip_prefix("traefik_entrypoint_") {
            if s.label("entrypoint").starts_with("port-") {
                add(&mut snap.total, s, kind);
            }
        } else if let Some(kind) = s.name.strip_prefix("traefik_router_") {
            if let Some(app) = app_of(s.label("router")) {
                add(snap.apps.entry(app.to_string()).or_default(), s, kind);
            }
        } else if s.name == "traefik_open_connections" && s.label("entrypoint").starts_with("port-")
        {
            snap.open_connections += s.value;
        }
    }
    snap
}

/// One sample a minute, oldest first, at most [`KEEP`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Ring {
    pub samples: Vec<Snapshot>,
}

impl Ring {
    pub fn push(&mut self, snap: Snapshot) {
        // A sample from before Traefik's restart is no baseline for one after.
        if let (Some(last), Some(started)) = (self.samples.last(), snap.started) {
            if last.started.is_some_and(|s| s != started) {
                self.samples.clear();
            }
        }
        self.samples.push(snap);
        let extra = self.samples.len().saturating_sub(KEEP);
        self.samples.drain(..extra);
    }
}

/// Seconds since the epoch as RFC 3339, in UTC.
#[must_use]
pub fn rfc3339(secs: u64) -> String {
    let days = (secs / 86_400).cast_signed();
    let rest = secs % 86_400;
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

fn whole(n: f64) -> Value {
    json!(Counters::integer(n.max(0.0).round()))
}

/// What GET /api/statistics answers when there is nothing to read.
#[must_use]
pub fn unavailable(reason: &str) -> Value {
    json!({
        "available": false,
        "reason": reason,
        "since": null,
        "totals": {},
        "codes": {},
        "protocols": {},
        "perMinute": [],
        "routes": [],
    })
}

/// The page's answer: `live` for the counts since Traefik started, the
/// ring for the hour, and each app's LAN port from Traefik's routers.
#[must_use]
pub fn report(live: &Snapshot, ring: &Ring, ports: &BTreeMap<String, u16>) -> Value {
    let t = &live.total;
    let mut per_minute = Vec::new();
    // The live sample closes the newest minute when it is a minute on.
    let mut samples: Vec<&Snapshot> = ring.samples.iter().collect();
    if samples.last().is_none_or(|last| live.at >= last.at + 60) {
        samples.push(live);
    }
    for pair in samples.windows(2) {
        let d = pair[1].total.since(&pair[0].total);
        per_minute.push(json!({
            "at": rfc3339(pair[0].at - pair[0].at % 60),
            "requests": whole(d.requests()),
            "serverErrors": whole(d.codes[4]),
            "bytesOut": whole(d.bytes_out),
            "p95Ms": d.p95_ms(),
        }));
    }
    let start = per_minute.len().saturating_sub(KEEP - 1);
    let per_minute: Vec<Value> = per_minute.split_off(start);

    let oldest = samples.first().copied().unwrap_or(live);
    let mut names: Vec<&String> = live.apps.keys().chain(ports.keys()).collect();
    names.sort();
    names.dedup();
    let routes: Vec<Value> = names
        .into_iter()
        .map(|name| {
            let now = live.apps.get(name).cloned().unwrap_or_default();
            let hour = now.since(&oldest.apps.get(name).cloned().unwrap_or_default());
            let mut r = Map::new();
            r.insert("name".into(), json!(name));
            r.insert("host".into(), Value::Null);
            if let Some(port) = ports.get(name) {
                r.insert("port".into(), json!(port));
            }
            r.insert("requests".into(), whole(now.requests()));
            r.insert("serverErrors".into(), whole(now.codes[4]));
            r.insert("bytesOut".into(), whole(now.bytes_out));
            r.insert("p95Ms".into(), json!(hour.p95_ms()));
            Value::Object(r)
        })
        .collect();

    json!({
        "available": true,
        "reason": null,
        "since": live.started.or(oldest.started).map(rfc3339),
        "totals": {
            "requests": whole(t.requests()),
            "clientErrors": whole(t.codes[3]),
            "serverErrors": whole(t.codes[4]),
            "bytesIn": whole(t.bytes_in),
            "bytesOut": whole(t.bytes_out),
            "openConnections": whole(live.open_connections),
        },
        "codes": {
            "1xx": whole(t.codes[0]),
            "2xx": whole(t.codes[1]),
            "3xx": whole(t.codes[2]),
            "4xx": whole(t.codes[3]),
            "5xx": whole(t.codes[4]),
        },
        // Traefik's metrics say http, websocket, sse or grpc, never which
        // HTTP version, and the app ports speak plain HTTP.
        "protocols": {},
        "perMinute": per_minute,
        "routes": routes,
    })
}

/// Each app's LAN port, from Traefik's `GET /api/http/routers`: a router
/// `app-<name>@…` on the entrypoint `port-<n>`.
#[must_use]
pub fn ports(routers: &Value) -> BTreeMap<String, u16> {
    let mut out = BTreeMap::new();
    for r in routers.as_array().into_iter().flatten() {
        let Some(app) = r.get("name").and_then(Value::as_str).and_then(app_of) else {
            continue;
        };
        let port = r
            .get("entryPoints")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .find_map(|ep| ep.strip_prefix("port-")?.parse::<u16>().ok());
        if let Some(port) = port {
            out.insert(app.to_string(), port);
        }
    }
    out
}

#[cfg(test)]
mod tests;
