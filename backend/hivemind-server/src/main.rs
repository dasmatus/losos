//! losos-hivemind: keeps people's hives on this box and talks to other
//! boxes. Run by `modules/hivemind.nix` as its own user.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use losos_hivemind::hybrid::Signer;
use losos_hivemind_server::index::Index;
use losos_hivemind_server::service::Service;

/// Where the service finds what it needs; each from the environment.
struct Config;

impl Config {
    fn var(name: &str, default: &str) -> String {
        std::env::var(name).unwrap_or_else(|_| default.to_string())
    }

    /// The `hivemind-seed` credential: 64 hex characters.
    fn seed() -> Option<[u8; 32]> {
        let dir = std::env::var("CREDENTIALS_DIRECTORY").ok()?;
        let text = std::fs::read_to_string(PathBuf::from(dir).join("hivemind-seed")).ok()?;
        let text = text.trim();
        let mut seed = [0u8; 32];
        for (i, out) in seed.iter_mut().enumerate() {
            *out = u8::from_str_radix(text.get(i * 2..i * 2 + 2)?, 16).ok()?;
        }
        Some(seed)
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let state = PathBuf::from(Config::var(
        "LOSOS_HIVEMIND_STATE",
        "/var/lib/losos-hivemind",
    ));
    let socket = Config::var("LOSOS_HIVEMIND_SOCKET", "/run/losos-hivemind/link.sock");
    let Some(signer) = Config::seed().and_then(|s| Signer::from_seed(&s).ok()) else {
        eprintln!("<2>hivemind: the hivemind-seed credential is missing or unreadable");
        return ExitCode::FAILURE;
    };
    let index = match Index::open(&state.join("index.db")).await {
        Ok(i) => i,
        Err(e) => {
            eprintln!("<2>hivemind: the index does not open: {}", e.0);
            return ExitCode::FAILURE;
        }
    };
    let _ = std::fs::remove_file(&socket);
    let listener = match tokio::net::UnixListener::bind(&socket) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("<2>hivemind: cannot listen on {socket}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let service = Service {
        name: Config::var("LOSOS_HIVEMIND_NAME", "losos.local"),
        signer,
        index,
        objects: state.join("objects"),
    };
    Arc::new(service).run(listener).await;
    ExitCode::SUCCESS
}
