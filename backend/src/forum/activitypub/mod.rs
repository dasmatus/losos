//! The blogs on the fediverse: each blog is an `ActivityPub` actor found by
//! `WebFinger`, and a reply lands in the post's Forum topic. Requests are
//! signed as Mastodon reads them (draft-cavage, rsa-sha256). Keys are
//! fetched over https from public addresses only, with curl pinned by
//! `--resolve`, so a stranger cannot make the box call into its own LAN.

use super::store::{Article, Error, Result};
use base64::Engine as _;
use rsa::pkcs1v15::{Signature, SigningKey, VerifyingKey};
use rsa::pkcs8::{
    DecodePrivateKey, DecodePublicKey, EncodePrivateKey, EncodePublicKey, LineEnding,
};
use rsa::sha2::{Digest, Sha256};
use rsa::signature::{SignatureEncoding, Signer, Verifier};
use rsa::{RsaPrivateKey, RsaPublicKey};
use serde_json::{json, Value};
use std::io::Write;
use std::net::{IpAddr, ToSocketAddrs};
use std::process::{Command, Stdio};
use std::time::Duration;

/// The names `ActivityPub` gives to things, spelled as servers expect them.
#[derive(Clone, Copy)]
pub enum Vocabulary {
    /// The media type of every activity and actor.
    ActivityJson,
    /// The JSON-LD media type some servers send instead.
    LdJson,
    /// The audience that means everyone.
    Public,
}

impl Vocabulary {
    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            Vocabulary::ActivityJson => "application/activity+json",
            Vocabulary::LdJson => {
                "application/ld+json; profile=\"https://www.w3.org/ns/activitystreams\""
            }
            Vocabulary::Public => "https://www.w3.org/ns/activitystreams#Public",
        }
    }
}

/// The largest document read from another server.
#[derive(Clone, Copy)]
pub enum Document {
    Largest,
}

impl Document {
    #[must_use]
    pub fn bytes(self) -> usize {
        match self {
            Document::Largest => 256 * 1024,
        }
    }
}

mod actor;
mod net;
mod remote;
mod sign;
mod webfinger;
pub use actor::*;
pub use net::*;
pub use remote::*;
pub use sign::*;
pub use webfinger::*;

/// What every `ActivityPub` exchange starts from.
pub struct Federation;

impl Federation {
    /// Whether an `Accept` header asks for `ActivityPub` rather than a page.
    #[must_use]
    pub fn wants_activity(accept: &str) -> bool {
        accept.contains("application/activity+json") || accept.contains("application/ld+json")
    }

    /// A new key pair for a person, as PEM (public SPKI, private PKCS#8).
    pub(crate) fn make_keys() -> Result<(String, String)> {
        let private = RsaPrivateKey::new(&mut rand::rngs::OsRng, 2048)
            .map_err(|e| Error::Store(format!("no key: {e}")))?;
        let public = RsaPublicKey::from(&private)
            .to_public_key_pem(LineEnding::LF)
            .map_err(|e| Error::Store(e.to_string()))?;
        let private = private
            .to_pkcs8_pem(LineEnding::LF)
            .map_err(|e| Error::Store(e.to_string()))?
            .to_string();
        Ok((public, private))
    }
}

#[cfg(test)]
mod tests;
