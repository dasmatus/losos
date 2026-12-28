//! The check on a GPG key before it is seeded.

/// An armoured key on its way into the target file.
pub struct GpgKey;

impl GpgKey {
    /// Why an armoured key cannot go into a Nix indented string, if it
    /// cannot. Armour is base64 and header lines, so neither ever appears in
    /// a real one.
    #[must_use]
    pub fn fault(armored: &str) -> Option<&'static str> {
        if armored.contains("''") || armored.contains("${") {
            Some("it holds '' or ${, which no armoured key does")
        } else if !armored.contains("-----BEGIN PGP PUBLIC KEY BLOCK-----") {
            Some("it is not an armoured public key (gpg --armor --export <id>)")
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests;
