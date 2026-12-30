use ghcr_cache_core::{Counter, Counters, StatsPage};

#[test]
fn totals_count_requests_and_not_registry_lookups() {
    let counters = Counters::new();
    counters.add(Counter::NarInfoHit);
    counters.add(Counter::NarInfoHit);
    counters.add(Counter::NarInfoMiss);
    counters.add(Counter::LookupOk);
    counters.add(Counter::LookupRefused);
    let json = counters.json(7, 2);
    assert!(
        json.starts_with(r#"{"uptime":7,"cached":2,"total":3,"#),
        "{json}"
    );
    for part in [
        r#""narinfo_hit":2"#,
        r#""narinfo_miss":1"#,
        r#""pull_ok":1"#,
        r#""pull_refused":1}"#,
    ] {
        assert!(json.contains(part), "{part} in {json}");
    }
}

#[test]
fn the_page_escapes_the_repository_and_opens_on_the_totals() {
    let page = StatsPage::render("ghcr.io/<b>", &Counters::new().json(1, 0));
    assert!(page.contains("ghcr.io/&lt;b&gt;"));
    assert!(page.contains(r#"show({"uptime":1,"#));
    assert!(!page.contains("{{"));
}
