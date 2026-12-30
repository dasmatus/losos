use ghcr_cache_core::{Counter, Counters};

#[test]
fn totals_count_requests_and_not_registry_lookups() {
    let counters = Counters::new();
    counters.add(Counter::NarInfoHit);
    counters.add(Counter::NarInfoHit);
    counters.add(Counter::NarInfoMiss);
    counters.add(Counter::LookupOk);
    counters.add(Counter::LookupRefused);
    let json = counters.json(7, 2, "ghcr.io/a\"b", "[[3,0]]");
    assert!(
        json.starts_with(r#"{"uptime":7,"cached":2,"total":3,"#),
        "{json}"
    );
    for part in [
        r#""narinfo_hit":2"#,
        r#""narinfo_miss":1"#,
        r#""pull_ok":1"#,
        r#""pull_refused":1,"repository":"ghcr.io/a\"b","minutes":[[3,0]]}"#,
    ] {
        assert!(json.contains(part), "{part} in {json}");
    }
}

#[test]
fn the_chart_counts_what_nix_asked_about_paths() {
    assert!(Counter::NarInfoError.is_about_a_path() && Counter::NarInfoError.is_failure());
    assert!(Counter::NarHit.is_about_a_path() && !Counter::NarHit.is_failure());
    assert!(!Counter::CacheInfo.is_about_a_path() && !Counter::LookupOk.is_about_a_path());
}
