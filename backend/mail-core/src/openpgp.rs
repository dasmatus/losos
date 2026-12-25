//! Telling `OpenPGP` mail from any other.

/// Whether a message is `OpenPGP` mail: PGP/MIME (RFC 3156), or an armoured
/// block in its text.
pub struct Openpgp;

impl Openpgp {
    /// `encrypted` or `signed`, from a message's top-level `Content-Type`
    /// and the start of its text.
    #[must_use]
    pub fn kind(content_type: &str, text: &str) -> Option<&'static str> {
        let ct = content_type.to_ascii_lowercase();
        if ct.contains("multipart/encrypted") && ct.contains("application/pgp-encrypted") {
            return Some("encrypted");
        }
        if ct.contains("multipart/signed") && ct.contains("application/pgp-signature") {
            return Some("signed");
        }
        if text.contains("-----BEGIN PGP MESSAGE-----") {
            return Some("encrypted");
        }
        if text.contains("-----BEGIN PGP SIGNED MESSAGE-----") {
            return Some("signed");
        }
        None
    }
}
