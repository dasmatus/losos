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
mod tests {
    use super::*;

    #[test]
    fn a_phone_keeps_its_name_and_shares_it_with_no_other() {
        let [one, two] = [(); 2].map(|()| tempfile::tempdir().unwrap());
        let name = Phone::name(&one.path().join("app"), "iPhone");
        assert!(name.starts_with("iPhone ") && name.len() == 11, "{name}");
        assert_eq!(Phone::name(&one.path().join("app"), "iPhone"), name);
        // One in 65,536 of getting the same, so a few are asked.
        let others = (0..3).map(|at| two.path().join(at.to_string()));
        assert!(others
            .map(|at| Phone::name(&at, "iPhone"))
            .any(|other| other != name));
    }
}
