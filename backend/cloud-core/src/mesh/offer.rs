//! What a box may offer another, and what the other takes.

use super::{Address, MeshError};
use crate::collab::Perm;
use alloc::string::String;

/// An offer that arrived.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(build)]
pub struct Offer<'a> {
    share: &'a str,
    /// `alice@boxa.example`.
    owner: &'a str,
    /// `bob@boxb.example`.
    recipient: &'a str,
}

impl<'a> Offer<'a> {
    /// The login the offer is for here, on the box `me`, when `peer` sent
    /// it: a box can only offer its own people's files, to this box.
    ///
    /// # Errors
    /// An address does not parse, or the offer is not `peer`'s to make.
    pub fn login(&self, me: &str, peer: &str) -> Result<&'a str, MeshError> {
        let (login, host) = Address::split(self.recipient).ok_or(MeshError::BadAddress)?;
        let (_, owner_host) = Address::split(self.owner).ok_or(MeshError::BadAddress)?;
        if host != me
            || owner_host != peer
            || self.share.len() > 64
            || !self.share.bytes().all(|b| b.is_ascii_alphanumeric())
        {
            return Err(MeshError::Forbidden);
        }
        Ok(login)
    }

    /// Whether one box has offered as much as may wait unanswered at once.
    /// Offers are taken for anyone, known here or not, so that a share does
    /// not tell another box who has an account here; this keeps a box from
    /// filling the table.
    #[must_use]
    pub fn too_many(unanswered: u64) -> bool {
        unanswered >= 500
    }

    /// A name as it is kept: its first `most` characters.
    #[must_use]
    pub fn clip(text: &str, most: usize) -> String {
        text.chars().take(most).collect()
    }
}

/// A share on its way out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sent;

impl Sent {
    /// The box a share for `address` goes to, from the box `me`.
    ///
    /// # Errors
    /// The address does not parse or is on this box, or nothing is allowed.
    pub fn remote<'a>(address: &'a str, me: &str, perm: Perm) -> Result<&'a str, MeshError> {
        let (_, remote) = Address::split(address).ok_or(MeshError::BadAddress)?;
        if remote == me || perm == Perm::None {
            return Err(MeshError::BadAddress);
        }
        Ok(remote)
    }
}
