//! losos-hivemind: keeps people's hives on this box and talks to other
//! boxes. Run by `modules/hivemind.nix` as its own user.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use losos_hivemind::hybrid::Signer;
use losos_hivemind_server::ask::Ask;
use losos_hivemind_server::index::Index;
use losos_hivemind_server::pair_link::Pairing;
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
    let control = Config::var("LOSOS_HIVEMIND_CONTROL", "/run/losos-hivemind/control.sock");
    let args: Vec<String> = std::env::args().collect();
    if let Some(ask) = Ask::from_args(&args) {
        return ask.or_from(std::io::stdin().lock()).run(&control);
    }
    let state = PathBuf::from(Config::var(
        "LOSOS_HIVEMIND_STATE",
        "/var/lib/losos-hivemind",
    ));
    let listen = Config::var("LOSOS_HIVEMIND_LISTEN", "0.0.0.0:2334");
    let name = Config::var("LOSOS_HIVEMIND_NAME", "losos.local");
    let url = Config::var("LOSOS_HIVEMIND_URL", &format!("ws://{name}:2334"));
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
    let _ = std::fs::remove_file(&control);
    let desk = match tokio::net::UnixListener::bind(&control) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("<2>hivemind: cannot listen on {control}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let links = match tokio::net::TcpListener::bind(&listen).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("<2>hivemind: cannot listen on {listen}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let service = Arc::new(Service {
        me: Service::writer_id(&signer.public()),
        name,
        url,
        signer,
        index,
        objects: state.join("objects"),
        pairing: Pairing::default(),
        standby: Config::var("LOSOS_HIVEMIND_STANDBY", "0") == "1",
    });
    tokio::spawn(service.clone().desk(desk));
    let edge = Config::var("LOSOS_HIVEMIND_EDGE_DIR", "/run/losos-hivemind");
    tokio::spawn(service.clone().follow_edge(PathBuf::from(edge)));
    service.run(links).await;
    ExitCode::SUCCESS
}
