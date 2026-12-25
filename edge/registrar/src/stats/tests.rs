use super::*;

/// Lines as Traefik 3.7 writes them, trimmed to what the page reads.
fn exposition(requests: u64, errors: u64, fast: u64, slow: u64, started: u64) -> String {
    let total = fast + slow;
    format!(
        "# HELP traefik_entrypoint_requests_total How many HTTP requests processed on an entrypoint.\n\
             # TYPE traefik_entrypoint_requests_total counter\n\
             traefik_entrypoint_requests_total{{code=\"200\",entrypoint=\"websecure\",method=\"GET\",protocol=\"http\"}} {requests}\n\
             traefik_entrypoint_requests_total{{code=\"502\",entrypoint=\"websecure\",method=\"GET\",protocol=\"http\"}} {errors}\n\
             traefik_entrypoint_requests_total{{code=\"200\",entrypoint=\"metrics\",method=\"GET\",protocol=\"http\"}} 999\n\
             traefik_entrypoint_requests_bytes_total{{code=\"200\",entrypoint=\"websecure\",method=\"GET\",protocol=\"http\"}} 100\n\
             traefik_entrypoint_responses_bytes_total{{code=\"200\",entrypoint=\"websecure\",method=\"GET\",protocol=\"http\"}} {}\n\
             traefik_entrypoint_request_duration_seconds_bucket{{code=\"200\",entrypoint=\"websecure\",method=\"GET\",protocol=\"http\",le=\"0.1\"}} {fast}\n\
             traefik_entrypoint_request_duration_seconds_bucket{{code=\"200\",entrypoint=\"websecure\",method=\"GET\",protocol=\"http\",le=\"1\"}} {total}\n\
             traefik_entrypoint_request_duration_seconds_bucket{{code=\"200\",entrypoint=\"websecure\",method=\"GET\",protocol=\"http\",le=\"+Inf\"}} {total}\n\
             traefik_open_connections{{entrypoint=\"websecure\",protocol=\"TCP\"}} 3\n\
             traefik_service_requests_total{{code=\"200\",method=\"GET\",protocol=\"http\",service=\"nas@http\"}} {requests}\n\
             traefik_service_requests_total{{code=\"502\",method=\"GET\",protocol=\"http\",service=\"nas@http\"}} {errors}\n\
             traefik_service_requests_total{{code=\"200\",method=\"GET\",protocol=\"http\",service=\"prometheus@internal\"}} 5\n\
             traefik_service_responses_bytes_total{{code=\"200\",method=\"GET\",protocol=\"http\",service=\"nas@http\"}} {}\n\
             traefik_service_request_duration_seconds_bucket{{code=\"200\",method=\"GET\",protocol=\"http\",service=\"nas@http\",le=\"0.1\"}} {fast}\n\
             traefik_service_request_duration_seconds_bucket{{code=\"200\",method=\"GET\",protocol=\"http\",service=\"nas@http\",le=\"1\"}} {total}\n\
             traefik_service_request_duration_seconds_bucket{{code=\"200\",method=\"GET\",protocol=\"http\",service=\"nas@http\",le=\"+Inf\"}} {total}\n\
             process_start_time_seconds {started}\n",
        requests * 1000,
        requests * 1000,
    )
}

fn reading(requests: u64, errors: u64, fast: u64, slow: u64, started: u64) -> Reading {
    Reading::from_samples(&parse(&exposition(requests, errors, fast, slow, started)))
}

#[test]
fn labels_with_escapes_and_timestamps_parse() {
    let s = parse(
        "x{a=\"q\\\"uote\",b=\"back\\\\slash\",c=\"line\\nbreak\"} 2.5 1700000000000\n\
             y 3\n\
             # a comment\n\
             broken{a=\"1\" 4\n\
             z{le=\"+Inf\"} +Inf\n",
    );
    assert_eq!(s.len(), 3);
    assert_eq!(s[0].label("a"), Some("q\"uote"));
    assert_eq!(s[0].label("b"), Some("back\\slash"));
    assert_eq!(s[0].label("c"), Some("line\nbreak"));
    assert!((s[0].value - 2.5).abs() < f64::EPSILON);
    assert_eq!(s[1].name, "y");
    assert!(s[2].value.is_infinite());
}

#[test]
fn a_reading_leaves_out_the_metrics_entrypoint_and_traefiks_own_services() {
    let r = reading(10, 2, 9, 3, 1_000);
    assert!((r.requests - 12.0).abs() < f64::EPSILON);
    assert!((r.codes[0] - 10.0).abs() < f64::EPSILON);
    assert!((r.codes[3] - 2.0).abs() < f64::EPSILON);
    assert!((r.open_connections - 3.0).abs() < f64::EPSILON);
    assert_eq!(r.services.keys().collect::<Vec<_>>(), ["nas"]);
    assert_eq!(r.started, Some(1_000.0));
}

#[test]
fn the_95th_percentile_interpolates_inside_its_bucket() {
    // 90 of 100 under 0.1 s, all under 1 s: the 95th falls halfway
    // through the 0.1–1 s bucket.
    let b: Buckets = [(0.1, 90.0), (1.0, 100.0), (f64::INFINITY, 100.0)]
        .into_iter()
        .map(|(le, n)| (Bound(le), n))
        .collect();
    let p = p95_ms(&b).unwrap();
    assert!((p - 550.0).abs() < 1e-6, "{p}");
    // Past the last finite bound: that bound.
    let b: Buckets = [(0.1, 1.0), (f64::INFINITY, 100.0)]
        .into_iter()
        .map(|(le, n)| (Bound(le), n))
        .collect();
    assert!((p95_ms(&b).unwrap() - 100.0).abs() < 1e-6);
    assert_eq!(p95_ms(&Buckets::new()), None);
}

#[test]
fn minutes_hold_what_was_added_and_a_restart_counts_from_zero() {
    let mut ring = Ring::default();
    // A minute boundary: 1_800_000_000 is a multiple of 60.
    let t0 = 1_800_000_000;
    ring.record(reading(100, 0, 100, 0, 1_000), t0);
    // The first reading belongs to no minute.
    let doc = ring.document(&BTreeMap::new(), t0);
    assert_eq!(doc["perMinute"].as_array().unwrap().len(), 0);
    assert_eq!(doc["totals"]["requests"], 100.0);

    ring.record(reading(110, 1, 108, 3, 1_000), t0 + 15);
    ring.record(reading(130, 1, 125, 6, 1_000), t0 + 30);
    ring.record(reading(140, 2, 130, 12, 1_000), t0 + 75);
    let doc = ring.document(&BTreeMap::new(), t0 + 75);
    let minutes = doc["perMinute"].as_array().unwrap();
    assert_eq!(minutes.len(), 2);
    assert_eq!(minutes[0]["at"], rfc3339(t0));
    assert_eq!(minutes[0]["requests"], 31.0);
    assert_eq!(minutes[0]["serverErrors"], 1.0);
    assert_eq!(minutes[1]["requests"], 11.0);

    // Traefik restarted: its counters start again, and all of it is new.
    ring.record(reading(5, 0, 5, 0, 2_000), t0 + 130);
    let doc = ring.document(&BTreeMap::new(), t0 + 130);
    let minutes = doc["perMinute"].as_array().unwrap();
    assert_eq!(minutes.len(), 3);
    assert_eq!(minutes[2]["requests"], 5.0);
    assert_eq!(doc["totals"]["requests"], 5.0);
    assert_eq!(doc["since"], rfc3339(2_000));
}

#[test]
fn minutes_older_than_an_hour_drop_off() {
    let mut ring = Ring::default();
    // A minute boundary: 1_800_000_000 is a multiple of 60.
    let t0 = 1_800_000_000;
    ring.record(reading(0, 0, 0, 0, 1), t0);
    for i in 1..=70_u64 {
        ring.record(reading(i, 0, i, 0, 1), t0 + i * 60);
    }
    let now = t0 + 70 * 60;
    let doc = ring.document(&BTreeMap::new(), now);
    let minutes = doc["perMinute"].as_array().unwrap();
    assert_eq!(minutes.len(), MINUTES);
    assert_eq!(minutes.last().unwrap()["at"], rfc3339(now));
    // An hour with no reading leaves nothing on the chart.
    let doc = ring.document(&BTreeMap::new(), now + 3_600);
    assert_eq!(doc["perMinute"].as_array().unwrap().len(), 0);
}

#[test]
fn routes_carry_their_host_and_the_hours_percentile() {
    let mut ring = Ring::default();
    // A minute boundary: 1_800_000_000 is a multiple of 60.
    let t0 = 1_800_000_000;
    ring.record(reading(0, 0, 0, 0, 1), t0);
    ring.record(reading(20, 0, 19, 1, 1), t0 + 20);
    let hosts: BTreeMap<String, String> =
        [("nas".to_string(), "nas.example.org".to_string())].into();
    let doc = ring.document(&hosts, t0 + 20);
    let route = &doc["routes"][0];
    assert_eq!(route["name"], "nas");
    assert_eq!(route["host"], "nas.example.org");
    assert_eq!(route["requests"], 20.0);
    assert!(route["p95Ms"].as_f64().is_some());
    assert_eq!(doc["routes"].as_array().unwrap().len(), 1);
}

#[test]
fn nothing_read_yet_says_why() {
    let mut ring = Ring::default();
    let doc = ring.document(&BTreeMap::new(), 0);
    assert_eq!(doc["available"], false);
    ring.failed("Traefik did not answer on 127.0.0.1:8091".into());
    let doc = ring.document(&BTreeMap::new(), 0);
    assert_eq!(doc["reason"], "Traefik did not answer on 127.0.0.1:8091");
}

#[test]
fn rfc3339_formats_utc() {
    assert_eq!(rfc3339(0), "1970-01-01T00:00:00Z");
    assert_eq!(rfc3339(951_782_400), "2000-02-29T00:00:00Z");
    assert_eq!(rfc3339(1_792_675_451), "2026-10-22T13:24:11Z");
}
