use ghcr_cache_core::Failures;

#[test]
fn cooldown_refuses_then_readmits_one_attempt() {
    let mut failures = Failures::new();
    let hash = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    assert!(!failures.refuse(hash, 1000, 3, 600));
    failures.record(hash, 1000);
    failures.record(hash, 1001);
    assert!(!failures.refuse(hash, 1002, 3, 600));
    failures.record(hash, 1002);
    assert!(failures.refuse(hash, 1100, 3, 600));
    assert!(failures.refuse(hash, 1601, 3, 600));
    assert!(!failures.refuse(hash, 2203, 3, 600));
    assert!(failures.refuse(hash, 2204, 3, 600));
}

#[test]
fn clear_forgets_strikes() {
    let mut failures = Failures::new();
    let hash = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    failures.record(hash, 10);
    failures.record(hash, 10);
    failures.clear(hash);
    assert!(!failures.refuse(hash, 11, 1, 600));
}
