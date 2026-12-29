//! Deadline and cooldown, through the real cache against a registry that
//! accepts connections and never answers (the wedged-downloader case).

use std::{
    io::Read as _,
    net::TcpListener,
    path::PathBuf,
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

use ghcr_cache_core::Config;
use losos_ghcr_cache::Cache;

fn temp_cache(label: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!("ghcr-cache-{label}-{}", std::process::id()));
    let _removed = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("temp cache dir");
    directory
}

#[test]
fn wedged_registry_fails_fast_then_cooldown_refuses_instantly() {
    let registry = TcpListener::bind("127.0.0.1:0").expect("bind registry");
    let registry_port = registry.local_addr().expect("registry addr").port();
    thread::spawn(move || {
        for stream in registry.incoming().flatten() {
            thread::spawn(move || {
                let mut held = stream;
                let mut sink = [0u8; 1024];
                let _read = held.read(&mut sink);
                thread::sleep(Duration::from_secs(30));
            });
        }
    });

    let directory = temp_cache("deadline");
    let config = Config::from_pairs([
        (
            "LOSOS_GHCR_CACHE_DIR".to_string(),
            directory.to_string_lossy().into_owned(),
        ),
        (
            "LOSOS_GHCR_CACHE_REGISTRY_URL".to_string(),
            format!("http://127.0.0.1:{registry_port}"),
        ),
        ("LOSOS_GHCR_CACHE_PULL_TIMEOUT".to_string(), "1".to_string()),
        (
            "LOSOS_GHCR_CACHE_FAILURE_LIMIT".to_string(),
            "3".to_string(),
        ),
        ("LOSOS_GHCR_CACHE_COOLDOWN".to_string(), "600".to_string()),
    ]);
    let cache = Arc::new(Cache::new(config));
    let hash = "00000000000000000000000000000000";

    for _attempt in 1..=3 {
        let started = Instant::now();
        assert!(!cache.fetch_artifact(hash));
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "deadline did not fire: {:?}",
            started.elapsed()
        );
    }

    let started = Instant::now();
    assert!(!cache.fetch_artifact(hash));
    assert!(
        started.elapsed() < Duration::from_secs(1),
        "cooldown did not refuse instantly"
    );
    let _removed = std::fs::remove_dir_all(&directory);
}
