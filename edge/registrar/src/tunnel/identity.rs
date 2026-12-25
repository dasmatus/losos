//! The key an edge's tunnel is known by.

use super::{Identity, SERVER_NAME};
use miette::IntoDiagnostic;
use miette::Result;
use miette::WrapErr;
use rustls::pki_types::CertificateDer;
use std::path::Path;

/// The key an edge's tunnel is known by.
pub struct TunnelIdentity;

impl TunnelIdentity {
    /// The certificate in `dir`, or a new one made there on first start:
    /// `cert.der`, `key.der` (0600) and `pin` (0644). Kept across restarts:
    /// every box holds the pin, and a new one would cut them all off.
    /// # Errors
    /// When the files cannot be read, made or written.
    pub fn load_or_make_identity(dir: &Path) -> Result<Identity> {
        let cert_path = dir.join("cert.der");
        let key_path = dir.join("key.der");
        let identity =
            if let (Ok(cert), Ok(key)) = (std::fs::read(&cert_path), std::fs::read(&key_path)) {
                Identity {
                    cert: CertificateDer::from(cert),
                    key,
                }
            } else {
                let made = rcgen::generate_simple_self_signed(vec![SERVER_NAME.to_string()])
                    .into_diagnostic()
                    .wrap_err("make the tunnel's certificate")?;
                std::fs::create_dir_all(dir)
                    .into_diagnostic()
                    .wrap_err_with(|| format!("create {}", dir.display()))?;
                let identity = Identity {
                    cert: made.cert.der().clone(),
                    key: made.signing_key.serialize_der(),
                };
                Self::write_mode(&key_path, &identity.key, 0o600)?;
                Self::write_mode(&cert_path, identity.cert.as_ref(), 0o644)?;
                tracing::info!("made the tunnel's certificate in {}", dir.display());
                identity
            };
        Self::write_mode(
            &dir.join("pin"),
            format!("{}\n", identity.pin()).as_bytes(),
            0o644,
        )?;
        Ok(identity)
    }

    pub(super) fn write_mode(path: &Path, bytes: &[u8], mode: u32) -> Result<()> {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        let tmp = path.with_extension("new");
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(mode)
            .open(&tmp)
            .into_diagnostic()
            .wrap_err_with(|| format!("write {}", tmp.display()))?;
        std::io::Write::write_all(&mut f, bytes).into_diagnostic()?;
        f.sync_all().into_diagnostic()?;
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(mode)).into_diagnostic()?;
        std::fs::rename(&tmp, path)
            .into_diagnostic()
            .wrap_err_with(|| format!("rename into {}", path.display()))
    }
}
