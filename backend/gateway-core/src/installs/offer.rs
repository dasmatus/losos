//! What travels between the edge and the boxes that prepare the image.

use alloc::string::String;
use core::net::Ipv4Addr;

use serde::{Deserialize, Serialize};

/// The packet the edge broadcasts on its network: who can install a new PC?
/// It carries nothing a box believes. The box answers the edge it already
/// uses, and nobody else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Discover {
    /// The UDP port the boxes listen on.
    Port = 4793,
}

impl Discover {
    /// The port, as the socket takes it.
    #[must_use]
    pub fn port() -> u16 {
        Self::Port as u16
    }

    /// The whole packet.
    #[must_use]
    pub fn packet() -> &'static [u8] {
        b"losos netboot discover v1\n"
    }

    /// Whether `bytes` are that packet.
    #[must_use]
    pub fn is_in(bytes: &[u8]) -> bool {
        bytes == Self::packet()
    }
}

/// An install image a box serves on `http://<address>/netboot/<id>/`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, build)]
pub struct Image {
    address: Ipv4Addr,
    /// The folder's name, which changes with the image.
    id: String,
    /// The kernel's command line.
    cmdline: String,
}

impl Image {
    /// Whether the edge may write this into a PC's boot script: an address of
    /// a private network, a plain folder name, and one line of printable text
    /// with nothing iPXE would expand or split on.
    #[must_use]
    pub fn is_plain(&self) -> bool {
        let named = |byte: u8| byte.is_ascii_alphanumeric() || b".-_+".contains(&byte);
        let printable =
            |byte: u8| (b' '..=b'~').contains(&byte) && !b"${}|&;#\\\"'`".contains(&byte);
        (self.address.is_private() || self.address.is_link_local())
            && !self.id.is_empty()
            && self.id.len() <= 128
            && !self.id.starts_with('.')
            && self.id.bytes().all(named)
            && self.cmdline.starts_with("init=/nix/store/")
            && self.cmdline.len() <= 1024
            && self.cmdline.bytes().all(printable)
    }

    /// The address of one of its files.
    #[must_use]
    pub fn file(&self, name: &str) -> String {
        alloc::format!("http://{}/netboot/{}/{name}", self.address, self.id)
    }
}

/// The settings a new box starts with: another box's, signed by it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, build)]
pub struct Lease {
    /// The text of `modules/overrides.nix`.
    overrides: String,
    /// The signature file over it (`losos_mesh_core::Seal`).
    seal: String,
    /// The key it is signed with, which the new box goes on trusting.
    key: String,
}

/// A box's answer to [`Discover`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, build)]
pub struct Offer {
    /// `None` while the box is still preparing it.
    image: Option<Image>,
    lease: Lease,
}

#[cfg(test)]
mod tests;
