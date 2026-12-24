//! The names and texts an operation carries, and the shapes they may have.

use crate::Size;

/// Whether a text is what the edge would take for each kind of name.
pub struct Name;

impl Name {
    /// A registrar listing or order id.
    pub(crate) fn is_id(id: &str) -> bool {
        !id.is_empty()
            && id.len() <= Size::Id.value()
            && id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    }

    /// A model id in the edge's catalogue: `[a-z0-9-]`, 1 to 64 characters.
    pub(crate) fn is_model(id: &str) -> bool {
        (1..=64).contains(&id.len())
            && id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    }

    /// A meter id the edge made: `mtr_` and lowercase hex.
    pub(crate) fn is_meter(id: &str) -> bool {
        id.strip_prefix("mtr_").is_some_and(|hex| {
            !hex.is_empty()
                && hex.len() <= 48
                && hex
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        })
    }

    /// A catalogue image id (`ubuntu-24.04`) or one of the owner's uploads
    /// (`upl_<hex>`).
    pub(crate) fn is_image(id: &str) -> bool {
        if let Some(hex) = id.strip_prefix("upl_") {
            return Self::is_upload_hex(hex);
        }
        let mut bytes = id.bytes();
        id.len() <= 40
            && bytes
                .next()
                .is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-')
    }

    pub(crate) fn is_upload_hex(hex: &str) -> bool {
        !hex.is_empty() && hex.len() <= 48 && hex.bytes().all(|b| b.is_ascii_hexdigit())
    }

    /// A machine's or an image's name: 1 to 40 characters, none of them a
    /// control character.
    pub(crate) fn is_display_name(name: &str) -> bool {
        let count = name.trim().chars().count();
        (1..=40).contains(&count) && !name.chars().any(char::is_control)
    }

    /// Cloud-init user data the edge will take: a `#cloud-config` document or
    /// a script, at most [`Size::UserData`] bytes.
    pub(crate) fn is_user_data(text: &str) -> bool {
        text.len() <= Size::UserData.value()
            && (text.starts_with("#cloud-config") || text.starts_with("#!"))
            && !text.contains('\0')
    }

    /// A plausible domain name, lowercase: letters, digits, hyphens, dots.
    /// The edge refuses the rest with a sentence of its own.
    #[must_use]
    pub fn is_domain(name: &str) -> bool {
        !name.is_empty()
            && name.len() <= Size::DomainName.value()
            && name.contains('.')
            && name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'.')
    }
}
