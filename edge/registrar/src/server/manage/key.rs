//! The manage key: 64 hex characters, made on the first start.

use std::path::Path;

use miette::{miette, Context, IntoDiagnostic, Result};

use crate::action::Action;
use crate::identity::to_hex;

/// Where the key comes from.
pub(super) struct ManageKey;

impl ManageKey {
    /// Read the key in `path`, or make one when there is no file.
    ///
    /// # Errors
    /// The file cannot be read or written, or does not hold a key.
    pub(super) fn load_or_make(path: &Path) -> Result<String> {
        match std::fs::read_to_string(path) {
            Ok(text) => {
                let key = text.trim().to_string();
                if key.len() == 64 && key.bytes().all(|b| b.is_ascii_hexdigit()) {
                    Ok(key)
                } else {
                    Err(miette!(
                        "{} does not hold a key (64 hex characters)",
                        path.display()
                    ))
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                use ring::rand::SecureRandom;
                use std::io::Write;
                use std::os::unix::fs::OpenOptionsExt;
                let mut bytes = [0u8; 32];
                ring::rand::SystemRandom::new()
                    .fill(&mut bytes)
                    .map_err(|_| miette!("the system random source failed"))?;
                let key = to_hex(&bytes);
                if let Some(dir) = path.parent() {
                    std::fs::create_dir_all(dir)
                        .into_diagnostic()
                        .wrap_err_with(|| format!("create {}", dir.display()))?;
                }
                let tmp = path.with_extension("new");
                let mut f = std::fs::OpenOptions::new()
                    .write(true)
                    .create(true)
                    .truncate(true)
                    .mode(0o600)
                    .open(&tmp)
                    .into_diagnostic()
                    .wrap_err_with(|| format!("write {}", tmp.display()))?;
                writeln!(f, "{key}").into_diagnostic()?;
                f.sync_all().into_diagnostic()?;
                std::fs::rename(&tmp, path)
                    .into_diagnostic()
                    .wrap_err_with(|| format!("write {}", path.display()))?;
                tracing::info!(target: Action::Serve.target(), "made the manage key at {}", path.display());
                Ok(key)
            }
            Err(e) => Err(e)
                .into_diagnostic()
                .wrap_err_with(|| format!("read {}", path.display())),
        }
    }
}
