//! macOS: the login keychain trusts the gate's certificate for one box
//! host, for TLS only, once. macOS asks the owner's password to change
//! trust, so this runs only when `security` says it is not trusted yet.

use std::process::Command;

use crate::pem::Pem;
use crate::Failure;

pub(crate) struct Keychain;

impl Keychain {
    /// Trust `der` as `host`'s certificate in the login keychain.
    /// # Errors
    /// When the file cannot be written or the owner declines.
    pub(crate) fn trust(host: &str, der: &[u8]) -> Result<(), Failure> {
        let folder = std::env::temp_dir().join("losos-gate");
        std::fs::create_dir_all(&folder).map_err(|error| Keychain::failed(&error))?;
        let file = folder.join(format!("{}.pem", host.replace([':', '/'], "_")));
        std::fs::write(&file, Pem::certificate(der)).map_err(|error| Keychain::failed(&error))?;
        let trusted = Command::new("/usr/bin/security")
            .args(["verify-cert", "-q", "-L", "-p", "ssl", "-s", host, "-c"])
            .arg(&file)
            .status()
            .is_ok_and(|status| status.success());
        if trusted {
            return Ok(());
        }
        let added = Command::new("/usr/bin/security")
            .args([
                "add-trusted-cert",
                "-r",
                "trustAsRoot",
                "-p",
                "ssl",
                "-s",
                host,
            ])
            .arg(&file)
            .status()
            .map_err(|error| Keychain::failed(&error))?;
        if added.success() {
            Ok(())
        } else {
            Err(Failure::new(
                "losos::keychain",
                "macOS did not trust the app's certificate for this box",
            ))
        }
    }

    fn failed(error: &std::io::Error) -> Failure {
        Failure::new("losos::keychain", error.to_string())
    }
}
