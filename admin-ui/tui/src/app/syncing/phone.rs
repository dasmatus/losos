//! What a phone is called on the box.

use std::path::Path;

/// This phone.
pub struct Phone;

impl Phone {
    /// `iPhone 3f9a`: `kind` and a number made once and kept in `private`,
    /// the app's own folder. The box replaces a password by its name, so two
    /// phones of one person must not share theirs.
    #[must_use]
    pub fn name(private: &Path, kind: &str) -> String {
        let file = private.join("device-name");
        let kept = std::fs::read_to_string(&file).unwrap_or_default();
        if !kept.trim().is_empty() {
            return kept.trim().to_string();
        }
        let name = format!("{kind} {:04x}", rand::random::<u16>());
        let written = std::fs::create_dir_all(private).and_then(|()| std::fs::write(&file, &name));
        if let Err(error) = written {
            tracing::warn!(%error, "this phone gets another name next time");
        }
        name
    }
}

#[cfg(test)]
mod tests;
