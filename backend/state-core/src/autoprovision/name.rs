//! The name a machine takes in the mesh.

use alloc::format;
use alloc::string::{String, ToString};

/// A machine's name on the mirror and in the mesh's folder.
pub struct BoxName;

impl BoxName {
    /// `name`, once it is lowercase letters, digits and dashes, at most 32
    /// of them and not starting with a dash.
    ///
    /// # Errors
    /// When the name breaks one of those rules.
    pub fn check(name: &str) -> Result<&str, String> {
        let plain = |b: &u8| b.is_ascii_lowercase() || b.is_ascii_digit();
        let bytes = name.as_bytes();
        if bytes.len() <= 32
            && bytes.first().is_some_and(plain)
            && bytes.iter().all(|b| plain(b) || *b == b'-')
        {
            Ok(name)
        } else {
            Err(format!(
                "--name must be lowercase letters, digits and dashes, at most 32 characters, got {name:?}"
            ))
        }
    }

    /// The name of a machine nobody named, `box-<8 hex>` from its machine
    /// ID. A missing or short ID gives `mesh-box`, which would collide, so a
    /// name an operator gives beats it.
    #[must_use]
    pub fn from_machine_id(id: &str) -> String {
        let hex: String = id.chars().filter(char::is_ascii_hexdigit).take(8).collect();
        if hex.len() < 8 {
            "mesh-box".to_string()
        } else {
            format!("box-{hex}")
        }
    }
}
