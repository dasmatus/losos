//! An account's name as a box tells it to its edge.

use ring::hmac;

/// HMAC-SHA256 under a box's token, cut to 128 bits, in hex.
pub struct Digest;

impl Digest {
    /// What `name` is called between the box holding `token` and its edge.
    /// Case and the space around a name do not count.
    #[must_use]
    pub fn account(token: &str, name: &str) -> String {
        Self::keyed(token, "losos sign-in account", name)
    }

    /// How well the box holding `token` suits `name`, the same at every ask.
    pub(super) fn score(token: &str, name: &str) -> String {
        Self::keyed(token, "losos sign-in choice", name)
    }

    fn keyed(token: &str, purpose: &str, name: &str) -> String {
        let key = hmac::Key::new(hmac::HMAC_SHA256, token.trim().as_bytes());
        let text = format!("{purpose}\n{}", name.trim().to_lowercase());
        let tag = hmac::sign(&key, text.as_bytes());
        crate::identity::to_hex(tag.as_ref().get(..16).unwrap_or_default())
    }
}
