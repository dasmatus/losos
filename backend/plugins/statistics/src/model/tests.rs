use super::*;
use crate::prom::parse;
use alloc::string::{String, ToString};
use alloc::{format, vec, vec::Vec};

fn metrics(notes_200: u32, notes_500: u32, started: u64) -> String {
    let total = notes_200 + notes_500;
    format!(
        r#"process_start_time_seconds {started}
traefik_entrypoint_requests_total{{code="200",entrypoint="port-30000",method="GET",protocol="http"}} {notes_200}
traefik_entrypoint_requests_total{{code="500",entrypoint="port-30000",method="GET",protocol="http"}} {notes_500}
traefik_entrypoint_requests_total{{code="404",entrypoint="port-30005",method="GET",protocol="http"}} 2
traefik_entrypoint_requests_total{{code="200",entrypoint="traefik",method="GET",protocol="http"}} 99
traefik_entrypoint_responses_bytes_total{{code="200",entrypoint="port-30000",method="GET",protocol="http"}} {bytes}
traefik_entrypoint_request_duration_seconds_bucket{{code="200",entrypoint="port-30000",method="GET",protocol="http",le="0.05"}} {notes_200}
traefik_entrypoint_request_duration_seconds_bucket{{code="200",entrypoint="port-30000",method="GET",protocol="http",le="+Inf"}} {notes_200}
traefik_entrypoint_request_duration_seconds_bucket{{code="500",entrypoint="port-30000",method="GET",protocol="http",le="0.05"}} 0
traefik_entrypoint_request_duration_seconds_bucket{{code="500",entrypoint="port-30000",method="GET",protocol="http",le="+Inf"}} {notes_500}
traefik_router_requests_total{{code="200",method="GET",protocol="http",router="app-notes@file",service="app-notes@file"}} {notes_200}
traefik_router_requests_total{{code="500",method="GET",protocol="http",router="app-notes@file",service="app-notes@file"}} {notes_500}
traefik_router_requests_total{{code="200",method="GET",protocol="http",router="dashboard@internal",service="api@internal"}} 7
traefik_router_responses_bytes_total{{code="200",method="GET",protocol="http",router="app-notes@file",service="app-notes@file"}} {bytes}
traefik_router_request_duration_seconds_bucket{{code="200",method="GET",protocol="http",router="app-notes@file",service="app-notes@file",le="0.05"}} {notes_200}
traefik_router_request_duration_seconds_bucket{{code="200",method="GET",protocol="http",router="app-notes@file",service="app-notes@file",le="+Inf"}} {total}
traefik_open_connections{{entrypoint="port-30000",protocol="TCP"}} 1
traefik_open_connections{{entrypoint="traefik",protocol="TCP"}} 1
"#,
        bytes = notes_200 * 100,
    )
}

#[test]
fn only_the_app_ports_and_routers_count() {
    let s = snapshot(&parse(&metrics(10, 1, 1_760_000_000)), 1_760_000_100);
    assert_eq!(s.started, Some(1_760_000_000));
    assert_eq!(s.total.requests().to_bits(), 13.0_f64.to_bits());
    assert_eq!(s.total.codes[3].to_bits(), 2.0_f64.to_bits());
    assert_eq!(s.total.codes[4].to_bits(), 1.0_f64.to_bits());
    assert_eq!(s.total.bytes_out.to_bits(), 1000.0_f64.to_bits());
    assert_eq!(s.open_connections.to_bits(), 1.0_f64.to_bits());
    assert_eq!(s.apps.keys().collect::<Vec<_>>(), vec!["notes"]);
    assert_eq!(s.apps["notes"].requests().to_bits(), 11.0_f64.to_bits());
}

#[test]
fn a_minute_is_the_difference_and_a_restart_a_new_baseline() {
    let mut ring = Ring::default();
    ring.push(snapshot(
        &parse(&metrics(10, 0, 1_760_000_000)),
        1_760_000_040,
    ));
    ring.push(snapshot(
        &parse(&metrics(25, 1, 1_760_000_000)),
        1_760_000_100,
    ));
    let live = snapshot(&parse(&metrics(30, 1, 1_760_000_000)), 1_760_000_130);
    let out = report(
        &live,
        &ring,
        &BTreeMap::from([("notes".to_string(), 30000)]),
    );
    let minutes = out["perMinute"].as_array().unwrap();
    // Two samples, and the live one only 30 s after the last: one minute.
    assert_eq!(minutes.len(), 1, "{out}");
    assert_eq!(minutes[0]["at"], "2025-10-09T08:54:00Z");
    assert_eq!(minutes[0]["requests"], 16);
    assert_eq!(minutes[0]["serverErrors"], 1);
    assert_eq!(out["totals"]["requests"], 33);
    assert_eq!(out["totals"]["clientErrors"], 2);
    assert_eq!(out["codes"]["5xx"], 1);
    assert_eq!(out["since"], "2025-10-09T08:53:20Z");
    assert_eq!(out["routes"][0]["name"], "notes");
    assert_eq!(out["routes"][0]["port"], 30000);
    assert_eq!(out["routes"][0]["host"], Value::Null);
    assert_eq!(out["routes"][0]["requests"], 31);

    // Traefik restarted: the old samples go, the new counters start over.
    ring.push(snapshot(
        &parse(&metrics(3, 0, 1_760_000_500)),
        1_760_000_560,
    ));
    assert_eq!(ring.samples().len(), 1);
}

#[test]
fn the_ring_keeps_an_hour() {
    let mut ring = Ring::default();
    for i in 0..100 {
        ring.push(snapshot(
            &parse(&metrics(i, 0, 1_760_000_000)),
            1_760_000_000 + 60 * u64::from(i),
        ));
    }
    assert_eq!(ring.samples().len(), KEEP);
    let live = snapshot(
        &parse(&metrics(100, 0, 1_760_000_000)),
        1_760_000_000 + 6000,
    );
    let out = report(&live, &ring, &BTreeMap::new());
    assert_eq!(out["perMinute"].as_array().unwrap().len(), 60);
}

#[test]
fn a_counter_that_went_down_counts_from_zero() {
    let before = Counters {
        codes: [0.0, 10.0, 0.0, 0.0, 0.0],
        ..Counters::default()
    };
    let after = Counters {
        codes: [0.0, 3.0, 0.0, 0.0, 0.0],
        ..Counters::default()
    };
    assert_eq!(after.since(&before).requests().to_bits(), 3.0_f64.to_bits());
}

#[test]
fn p95_interpolates_inside_its_bucket() {
    let c = Counters {
        buckets: BTreeMap::from([
            ("0.05".into(), 50.0),
            ("0.1".into(), 90.0),
            ("0.25".into(), 100.0),
            ("+Inf".into(), 100.0),
        ]),
        ..Counters::default()
    };
    // Rank 95 lies half way through the 0.1..0.25 bucket.
    assert_eq!(c.p95_ms(), Some(175.0));
    let slow = Counters {
        buckets: BTreeMap::from([("5".into(), 1.0), ("+Inf".into(), 10.0)]),
        ..Counters::default()
    };
    assert_eq!(slow.p95_ms(), Some(5000.0));
    assert_eq!(Counters::default().p95_ms(), None);
}

#[test]
fn ports_come_from_the_routers_entrypoints() {
    let routers = json!([
        { "name": "app-notes@file", "entryPoints": ["port-30000"] },
        { "name": "app-elsewhere@file", "entryPoints": ["port-30003"] },
        { "name": "api@internal", "entryPoints": ["traefik"] },
    ]);
    let p = ports(&routers);
    assert_eq!(p.len(), 2);
    assert_eq!(p["notes"], 30000);
    assert_eq!(p["elsewhere"], 30003);
}

#[test]
fn dates_are_rfc3339_in_utc() {
    assert_eq!(rfc3339(0), "1970-01-01T00:00:00Z");
    assert_eq!(rfc3339(951_782_400), "2000-02-29T00:00:00Z");
    assert_eq!(rfc3339(1_761_134_400), "2025-10-22T12:00:00Z");
}
