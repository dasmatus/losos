//! `losos-ghcr-cache`: the hosted and on-box GHCR-backed Nix cache proxy.

#![forbid(unsafe_code)]

use std::sync::Arc;

use losos_ghcr_cache::{Cache, HttpServer, Listener};

fn main() {
    let cache = Arc::new(Cache::from_env());
    let config = cache.config().clone();
    let systemd = config.socket_activation(std::process::id());
    let listener = if systemd {
        Listener::systemd()
    } else {
        Listener::bind(&config)
    };
    let listener = match listener {
        Ok(bound) => bound,
        Err(error) => {
            eprintln!("losos-ghcr-cache: failed to listen: {error}");
            std::process::exit(1);
        }
    };
    if systemd {
        eprintln!(
            "losos-ghcr-cache: serving {} via systemd socket activation",
            config.repository()
        );
    } else {
        eprintln!(
            "losos-ghcr-cache: serving {} on http://{}:{}/",
            config.repository(),
            config.host(),
            config.port()
        );
    }
    HttpServer::serve(&listener, &cache);
}
