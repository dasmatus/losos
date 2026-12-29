//! One artifact pull, on its own thread, against a deadline.
//!
//! The registry work runs in-process through `oci-client` (blocking API).
//! The caller waits on a channel with the pull timeout: a wedged registry
//! costs one detached thread, never the request thread, and the client's
//! own connect/read timeouts end the worker soon after.

use std::{fs::File, io::Write as _, path::Path, sync::mpsc, thread, time::Duration};

use ghcr_cache_core::{Config, NarInfo};
use oci_client::{
    blocking::{Client, ClientConfig, ClientProtocol},
    secrets::RegistryAuth,
    Reference,
};

/// The shared registry client and the pulls it runs.
pub(crate) struct Pull;

impl Pull {
    /// Builds the one client every pull shares (token cache included).
    pub(crate) fn client(config: &Config) -> Client {
        let request_timeout = Duration::from_secs(config.pull_timeout_secs().clamp(1, 30));
        let protocol = if config.registry_url().starts_with("http://") {
            ClientProtocol::Http
        } else {
            ClientProtocol::Https
        };
        Client::new(ClientConfig {
            protocol,
            connect_timeout: Some(request_timeout),
            read_timeout: Some(request_timeout),
            ..ClientConfig::default()
        })
    }

    /// Pulls `hash`'s layers into `staging`, or false past the deadline.
    pub(crate) fn run(client: &Client, config: &Config, hash: &str, staging: &Path) -> bool {
        let (sender, receiver) = mpsc::channel::<bool>();
        let shared_client = client.clone();
        let owned_config = config.clone();
        let owned_hash = hash.to_string();
        let owned_staging = staging.to_path_buf();
        let spawned = thread::Builder::new()
            .name("ghcr-pull".to_string())
            .stack_size(1024 * 1024)
            .spawn(move || {
                let outcome =
                    Pull::pull_layers(&shared_client, &owned_config, &owned_hash, &owned_staging);
                let _sent = sender.send(outcome);
            });
        if let Err(error) = spawned {
            eprintln!("losos-ghcr-cache: pull {hash} could not start its thread: {error}");
            return false;
        }
        match receiver.recv_timeout(Duration::from_secs(config.pull_timeout_secs())) {
            Ok(outcome) => outcome,
            Err(error) => {
                eprintln!("losos-ghcr-cache: pull {hash} timed out: {error}");
                false
            }
        }
    }

    /// The manifest, then each layer blob under its titled filename.
    fn pull_layers(client: &Client, config: &Config, hash: &str, staging: &Path) -> bool {
        let (reference_text, _plain_http) = config.reference(hash);
        let reference: Reference = match reference_text.parse() {
            Ok(parsed) => parsed,
            Err(error) => {
                eprintln!(
                    "losos-ghcr-cache: pull {hash} has a bad reference {reference_text}: {error}"
                );
                return false;
            }
        };
        let (manifest, _digest_text) =
            match client.pull_image_manifest(&reference, &RegistryAuth::Anonymous) {
                Ok(fetched) => fetched,
                Err(error) => {
                    eprintln!("losos-ghcr-cache: pull {hash} failed: {error}");
                    return false;
                }
            };
        if manifest.layers.is_empty() {
            eprintln!(
                "losos-ghcr-cache: {}:{hash} has no layers",
                config.repository()
            );
            return false;
        }
        for layer in &manifest.layers {
            let title = layer
                .annotations
                .as_ref()
                .and_then(|annotations| annotations.get("org.opencontainers.image.title"))
                .map(String::as_str);
            let Some(filename) = NarInfo::layer_filename(title, &layer.digest) else {
                eprintln!(
                    "losos-ghcr-cache: pull {hash} layer {} has no usable filename",
                    layer.digest
                );
                return false;
            };
            let destination = staging.join(filename);
            let mut file = match File::create(&destination) {
                Ok(created) => created,
                Err(error) => {
                    eprintln!(
                        "losos-ghcr-cache: pull {hash} cannot stage {}: {error}",
                        destination.display()
                    );
                    return false;
                }
            };
            if let Err(error) = client.pull_blob(&reference, layer, &mut file) {
                eprintln!(
                    "losos-ghcr-cache: pull {hash} layer {} failed: {error}",
                    layer.digest
                );
                return false;
            }
            let _flushed = file.flush();
        }
        true
    }
}
