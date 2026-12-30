//! The `LosOS` app's pinning gate: a loopback proxy for the app's web view.
//! A connection to a box the app checked is opened by the gate, let through
//! only when the box shows exactly the saved certificate, and handed to the
//! web view under the gate's own certificate, which only that web view
//! takes. Other hosts are tunnelled untouched.

use std::collections::HashMap;
use std::io;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use base64::Engine as _;
use tokio::net::TcpListener;

mod dial;
mod head;
mod mint;
mod names;
mod relay;
mod upstream;

use dial::Dial;
use mint::Mint;
pub use names::{Names, SystemNames};

/// What a box's connections must show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trust {
    /// Exactly this certificate (SHA-256, hex; colons and case aside).
    Pinned(String),
    /// A certificate one of the web's public authorities vouches for, by the
    /// roots built into the app, not the computer's.
    Public,
}

/// The running gate: its address, its key, and the boxes it holds to a pin.
#[derive(Clone)]
pub struct Gate {
    shared: Arc<Shared>,
    address: SocketAddr,
}

struct Shared {
    mint: Mint,
    dial: Dial,
    boxes: Mutex<HashMap<String, Trust>>,
}

impl Gate {
    /// Listen on a free loopback port and serve there until the process
    /// ends; `store` keeps the key and certificates across runs, and `names`
    /// finds the hosts. Must run inside a Tokio runtime.
    /// # Errors
    /// When no loopback port can be bound or the gate's key cannot be made.
    pub async fn start(store: Option<PathBuf>, names: Arc<dyn Names>) -> io::Result<Gate> {
        let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
        let address = listener.local_addr()?;
        let shared = Arc::new(Shared {
            mint: Mint::new(store)?,
            dial: Dial::new(names, Mutex::new(HashMap::new())),
            boxes: Mutex::new(HashMap::new()),
        });
        let serving = shared.clone();
        tokio::spawn(async move {
            while let Ok((client, _)) = listener.accept().await {
                let shared = serving.clone();
                tokio::spawn(async move { relay::Relay::new(shared).serve(client).await });
            }
        });
        Ok(Gate { shared, address })
    }

    /// Hold every later connection to `host`, on any port (cookies do not
    /// tell ports apart), to `trust`. Returns the gate's certificate for
    /// that host, DER, for the web view to take.
    /// # Errors
    /// When no certificate can be made for that host name.
    pub fn hold(&self, host: &str, trust: Trust) -> io::Result<Vec<u8>> {
        let host = Gate::host_key(host);
        let leaf = self.shared.mint.leaf(&host)?;
        self.shared
            .boxes
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(host, trust);
        Ok(leaf)
    }

    /// The address to give the web view as its HTTP proxy.
    #[must_use]
    pub fn proxy_url(&self) -> String {
        format!("http://{}", self.address)
    }

    /// The base64 SHA-256 of the gate's public key (`SubjectPublicKeyInfo`),
    /// the form Chromium's `--ignore-certificate-errors-spki-list` takes.
    #[must_use]
    pub fn key_hash(&self) -> String {
        base64::engine::general_purpose::STANDARD.encode(self.shared.mint.key_hash())
    }

    /// One spelling per host: lower case, no brackets, no final dot.
    fn host_key(host: &str) -> String {
        host.trim_start_matches('[')
            .trim_end_matches(']')
            .trim_end_matches('.')
            .to_ascii_lowercase()
    }
}

impl Shared {
    fn trust_for(&self, host: &str) -> Option<Trust> {
        self.boxes
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&Gate::host_key(host))
            .cloned()
    }
}
