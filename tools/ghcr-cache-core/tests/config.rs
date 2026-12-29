use ghcr_cache_core::Config;

fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

#[test]
fn defaults_match_the_old_script() {
    let config = Config::from_pairs(pairs(&[]));
    assert_eq!(config.host(), "127.0.0.1");
    assert_eq!(config.port(), 8787);
    assert_eq!(config.repository(), "ghcr.io/dasmatus/losos/nix-cache");
    assert_eq!(config.pull_timeout_secs(), 600);
    assert_eq!(config.cache_dir(), "/var/cache/losos-ghcr-cache");
    assert_eq!(config.keep_seconds(), 0);
    assert_eq!(config.failure_limit(), 3);
    assert_eq!(config.cooldown_secs(), 600);
    assert_eq!(config.max_pulls(), 4);
    assert_eq!(
        config.cache_info_body(),
        "StoreDir: /nix/store\nWantMassQuery: 1\nPriority: 25\n"
    );
}

#[test]
fn overrides_parse_and_empty_falls_back() {
    let config = Config::from_pairs(pairs(&[
        ("LOSOS_GHCR_CACHE_HOST", "0.0.0.0"),
        ("LOSOS_GHCR_CACHE_PORT", "10000"),
        ("LOSOS_GHCR_CACHE_MAX_PULLS", "0"),
        ("LOSOS_GHCR_CACHE_PRIORITY", ""),
    ]));
    assert_eq!(config.host(), "0.0.0.0");
    assert_eq!(config.port(), 10000);
    assert_eq!(config.max_pulls(), 1);
    assert!(config.cache_info_body().contains("Priority: 25"));
}

#[test]
fn reference_keeps_host_unless_overridden() {
    let hash = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let plain = Config::from_pairs(pairs(&[]));
    assert_eq!(
        plain.reference(hash),
        (
            "ghcr.io/dasmatus/losos/nix-cache:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_string(),
            false
        )
    );
    let local = Config::from_pairs(pairs(&[(
        "LOSOS_GHCR_CACHE_REGISTRY_URL",
        "http://127.0.0.1:5000/",
    )]));
    assert_eq!(
        local.reference(hash),
        (
            "127.0.0.1:5000/dasmatus/losos/nix-cache:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_string(),
            true
        )
    );
}

#[test]
fn staleness_and_socket_activation() {
    let config = Config::from_pairs(pairs(&[
        ("LOSOS_GHCR_CACHE_KEEP_SECONDS", "900"),
        ("LISTEN_FDS", "1"),
        ("LISTEN_PID", "4242"),
    ]));
    assert!(config.is_stale(100, 1001));
    assert!(!config.is_stale(100, 1000));
    assert!(config.socket_activation(4242));
    assert!(!config.socket_activation(4243));
    let kept = Config::from_pairs(pairs(&[]));
    assert!(!kept.is_stale(0, 999_999));
}
