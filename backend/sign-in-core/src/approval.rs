//! A box's word to the gateway it joined that one of its people is at the
//! page: the gateway asks with a token that works once, the person confirms
//! on the box, and the box signs the token and their name with the secret
//! that only it and the gateway hold.

use alloc::format;
use alloc::string::String;
use core::fmt::Write;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

use crate::token::Token;

/// Signs and checks the approval of one person for one ask.
pub struct Approval;

impl Approval {
    fn mac(secret: &str, ask: &Token, account: &str) -> Option<Hmac<Sha256>> {
        let mut mac = Hmac::<Sha256>::new_from_slice(secret.trim().as_bytes()).ok()?;
        // A token has no line break, so the two parts cannot run together.
        let text = format!("losos gateway sign-in\n{}\n{account}", ask.expose());
        mac.update(text.as_bytes());
        Some(mac)
    }

    /// The approval in hex, or nothing without a secret.
    #[must_use]
    pub fn sign(secret: &str, ask: &Token, account: &str) -> Option<String> {
        if secret.trim().is_empty() {
            return None;
        }
        let bytes = Self::mac(secret, ask, account)?.finalize().into_bytes();
        let mut hex = String::with_capacity(bytes.len() * 2);
        for byte in bytes {
            write!(hex, "{byte:02x}").ok()?;
        }
        Some(hex)
    }

    /// Whether `approval` is the box's for `account` and this `ask`.
    #[must_use]
    pub fn holds(secret: &str, ask: &Token, account: &str, approval: &str) -> bool {
        let Some(right) = Self::sign(secret, ask, account) else {
            return false;
        };
        let pairs = right.bytes().zip(approval.bytes());
        right.len() == approval.len()
            && pairs.fold(0, |differ, (mine, theirs)| differ | (mine ^ theirs)) == 0
    }
}

#[cfg(test)]
mod tests;
