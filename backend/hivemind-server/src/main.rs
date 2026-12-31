//! losos-hivemind: keeps people's hives on this box and talks to other
//! boxes. Run by `modules/hivemind.nix` as its own user.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use losos_hivemind::hybrid::Signer;
use losos_hivemind_server::ask::Ask;
use losos_hivemind_server::index::Index;
use losos_hivemind_server::pair_link::Pairing;
use losos_hivemind_server::service::Service;
use losos_hivemind_server::words::Words;
use losos_volumes::shelf::Shelf;
use tokio::net::UnixListener;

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

    /// The box's volume copies and the socket its volume service asks on,
    /// where `LOSOS_HIVEMIND_VOLUMES` names one (`modules/volumes.nix`).
    fn volumes(state: &Path) -> std::io::Result<Option<(Arc<Shelf>, UnixListener)>> {
        let Some(socket) = std::env::var_os("LOSOS_HIVEMIND_VOLUMES") else {
            return Ok(None);
        };
        let root = state.join("volumes");
        std::fs::create_dir_all(&root)?;
        let _ = std::fs::remove_file(&socket);
        let shelf = Shelf::new(root, Shelf::usual_lease());
        Ok(Some((Arc::new(shelf), UnixListener::bind(socket)?)))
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
            eprintln!("<2>hivemind: the index does not open: {}", e.value());
            return ExitCode::FAILURE;
        }
    };
    let _ = std::fs::remove_file(&control);
    let desk = match UnixListener::bind(&control) {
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
    let (shelf, volumes) = match Config::volumes(&state) {
        Ok(kept) => kept.unzip(),
        Err(error) => {
            eprintln!("<2>hivemind: cannot keep volumes: {error}");
            return ExitCode::FAILURE;
        }
    };
    let service = Arc::new(
        Service::build()
            .me(Service::writer_id(&signer.public()))
            .name(name)
            .url(url)
            .signer(signer)
            .index(index)
            .objects(state.join("objects"))
            .pairing(Pairing::default())
            .standby(Config::var("LOSOS_HIVEMIND_STANDBY", "0") == "1")
            .pooled(Config::var("LOSOS_HIVEMIND_POOL", "0") == "1")
            .shelf(shelf)
            .words(Words::default())
            .done(),
    );
    if let Some(shelf) = service.shelf().clone() {
        tokio::spawn(Service::move_volumes(shelf));
    }
    if let Some(volumes) = volumes {
        tokio::spawn(service.clone().volume_desk(volumes));
    }
    tokio::spawn(service.clone().desk(desk));
    let edge = Config::var("LOSOS_HIVEMIND_EDGE_DIR", "/run/losos-hivemind");
    tokio::spawn(service.clone().follow_edge(PathBuf::from(edge)));
    service.run(links).await;
    ExitCode::SUCCESS
}
