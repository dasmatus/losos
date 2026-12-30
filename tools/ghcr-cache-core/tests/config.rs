use ghcr_cache_core::Config;

fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect()
}

#[test]
fn defaults_suit_a_box() {
    let config = Config::from_pairs(pairs(&[]));
    assert_eq!(config.host(), "127.0.0.1");
    assert_eq!(config.port(), 8787);
    assert_eq!(config.repository(), "ghcr.io/dasmatus/losos/nix-cache");
    assert_eq!(config.registry_timeout_secs(), 10);
    assert_eq!(config.max_lookups(), 32);
    assert_eq!(config.absent_secs(), 300);
    assert!(!config.redirect_nars());
    assert_eq!(
        config.upstream_narinfo("abc"),
        "https://cache.nixos.org/abc.narinfo"
    );
    assert_eq!(
        config.cache_info_body(),
        "StoreDir: /nix/store\nWantMassQuery: 1\nPriority: 45\n"
    );
}

#[test]
fn overrides_parse_and_empty_falls_back() {
    let config = Config::from_pairs(pairs(&[
        ("LOSOS_GHCR_CACHE_HOST", "0.0.0.0"),
        ("LOSOS_GHCR_CACHE_PORT", "10000"),
        ("LOSOS_GHCR_CACHE_MAX_LOOKUPS", "0"),
        ("LOSOS_GHCR_CACHE_PRIORITY", ""),
        ("LOSOS_GHCR_CACHE_REDIRECT", "1"),
    ]));
    assert_eq!(config.host(), "0.0.0.0");
    assert_eq!(config.port(), 10000);
    assert_eq!(config.max_lookups(), 1);
    assert!(config.redirect_nars());
    assert!(config.cache_info_body().contains("Priority: 45"));
}

#[test]
fn the_registry_is_the_repositorys_host_unless_overridden() {
    let hosted = Config::from_pairs(pairs(&[])).registry();
    assert_eq!(
        hosted.manifest_url("tag"),
        "https://ghcr.io/v2/dasmatus/losos/nix-cache/manifests/tag"
    );
    let local = Config::from_pairs(pairs(&[(
        "LOSOS_GHCR_CACHE_REGISTRY_URL",
        "http://127.0.0.1:5000/",
    )]));
    assert_eq!(
        local.registry().blob_url("sha256:00"),
        "http://127.0.0.1:5000/v2/dasmatus/losos/nix-cache/blobs/sha256:00"
    );
}
