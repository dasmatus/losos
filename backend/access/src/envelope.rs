//! One call, sealed both ways: the request signed by the owner's key and
//! encrypted to the server's, the answer signed by the server and encrypted
//! back to the owner. `docs/terminal-access.md` is the contract.

use std::io::Read;
use std::sync::{Mutex, PoisonError};

pub use losos_access_core::envelope::Refusal;
use losos_access_core::envelope::{Claims, NonceWindow, Span};
use pgp::composed::{ArmorOptions, Message, MessageBuilder};
use pgp::crypto::hash::HashAlgorithm;
use pgp::crypto::sym::SymmetricKeyAlgorithm;
use pgp::types::Password;
use serde::{Deserialize, Serialize};

use crate::{
    keys::{HostKey, KeyError, Keyring, SeededKey},
    post_quantum::SealingSubkeys,
};

/// How far a request's `ts` may be from the server's clock.
pub const MAX_SKEW_SECS: i64 = Span::Skew.secs();
/// How long a nonce is remembered: twice the skew, so a request cannot be
/// replayed while its `ts` still passes.
pub const REPLAY_SECS: i64 = Span::Replay.secs();
/// The largest plaintext either side accepts. Settings, an apply body and
/// the option document all fit with room to spare.
const MAX_PLAINTEXT: u64 = 1 << 20;

/// What the client asked for, inside the envelope.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Request {
    pub v: u32,
    /// The fingerprint of the server's key the client pinned.
    pub host: String,
    pub token: String,
    pub method: String,
    pub path: String,
    pub ts: i64,
    pub nonce: String,
    #[serde(default)]
    pub body: serde_json::Value,
}

impl Request {
    fn claims(&self) -> Claims<'_> {
        Claims {
            version: self.v,
            host: &self.host,
            sent: self.ts,
            nonce: &self.nonce,
        }
    }
}

/// A request that decrypted, verified and is fresh.
#[derive(Debug)]
pub struct Opened {
    /// The seeded key that signed it.
    pub signer: SeededKey,
    pub request: Request,
}

/// Nonces seen in the last [`REPLAY_SECS`].
#[derive(Default)]
pub struct Replay {
    seen: Mutex<NonceWindow>,
}

impl Replay {
    /// Record `nonce`; refuse it if it was already seen.
    fn admit(&self, nonce: &str, now: i64) -> Result<(), Refusal> {
        let mut seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
        seen.admit(nonce, now)
    }
}

pub(crate) fn read_limited(msg: &mut Message<'_>) -> Result<Vec<u8>, Refusal> {
    let mut out = Vec::new();
    msg.take(MAX_PLAINTEXT + 1)
        .read_to_end(&mut out)
        .map_err(|_| Refusal::NotForThisHost)?;
    if out.len() as u64 > MAX_PLAINTEXT {
        return Err(Refusal::Malformed("larger than 1 MiB".into()));
    }
    Ok(out)
}

/// Open a request: decrypt it with `host`, find the seeded key in `ring`
/// that signed it, and check it is fresh and for this server. The token is
/// the caller's to check, against the returned signer.
/// # Errors
/// Why the call was refused.
pub fn open(
    host: &HostKey,
    ring: &Keyring,
    armored: &[u8],
    replay: &Replay,
    now: i64,
) -> Result<Opened, Refusal> {
    let (msg, _) = Message::from_armor(armored).map_err(|_| Refusal::NotForThisHost)?;
    if !msg.is_encrypted() {
        return Err(Refusal::NotForThisHost);
    }
    let mut msg = msg
        .decrypt(&Password::empty(), &host.secret)
        .map_err(|_| Refusal::NotForThisHost)?;
    if msg.is_compressed() {
        msg = msg.decompress().map_err(|_| Refusal::NotForThisHost)?;
    }
    if !msg.is_signed() {
        // Read nothing from an unsigned message: it has no author to answer.
        return Err(Refusal::Unsigned);
    }
    let plaintext = read_limited(&mut msg)?;
    let signer = ring
        .keys()
        .iter()
        .find(|k| k.verifiers().into_iter().any(|v| msg.verify(v).is_ok()))
        .ok_or(Refusal::Unsigned)?
        .clone();

    let request: Request =
        serde_json::from_slice(&plaintext).map_err(|e| Refusal::Malformed(e.to_string()))?;
    request.claims().check(host.fingerprint(), now)?;
    replay.admit(&request.nonce, now)?;
    Ok(Opened { signer, request })
}

/// The answer's plaintext.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Answer {
    pub v: u32,
    pub nonce: String,
    pub status: u16,
    pub body: serde_json::Value,
}

fn sign_and_encrypt(
    signer: &HostKey,
    recipient: &SeededKey,
    plaintext: Vec<u8>,
) -> Result<String, KeyError> {
    let mut rng = rand::rng();
    let mut builder =
        MessageBuilder::from_bytes("", plaintext).seipd_v1(&mut rng, SymmetricKeyAlgorithm::AES256);
    for sub in recipient.sealing_subkeys() {
        builder
            .encrypt_to_key(&mut rng, sub)
            .map_err(|e| KeyError::Pgp(format!("encrypting to {}: {e}", recipient.fingerprint)))?;
    }
    builder.sign(
        &signer.secret.primary_key,
        Password::empty(),
        HashAlgorithm::Sha256,
    );
    builder
        .to_armored_string(&mut rng, ArmorOptions::default())
        .map_err(|e| KeyError::Pgp(format!("sealing: {e}")))
}

/// Seal an answer to the key that signed the request.
///
/// # Errors
/// Why the call was refused.
pub fn seal(
    host: &HostKey,
    recipient: &SeededKey,
    nonce: &str,
    status: u16,
    body: serde_json::Value,
) -> Result<String, KeyError> {
    let answer = Answer {
        v: Claims::current_version(),
        nonce: nonce.to_string(),
        status,
        body,
    };
    let bytes = serde_json::to_vec(&answer).map_err(|e| KeyError::Pgp(e.to_string()))?;
    sign_and_encrypt(host, recipient, bytes)
}

/// The client's half, for tests and for Rust callers: seal `request` from
/// `client` to the server whose public key is `server`.
///
/// # Errors
/// Why the call was refused.
pub fn seal_request(
    client: &HostKey,
    server: &SeededKey,
    request: &Request,
) -> Result<String, KeyError> {
    let bytes = serde_json::to_vec(request).map_err(|e| KeyError::Pgp(e.to_string()))?;
    sign_and_encrypt(client, server, bytes)
}

/// The client's half: open an answer, which must be signed by `server`.
///
/// # Errors
/// Why the call was refused.
pub fn open_answer(
    client: &HostKey,
    server: &SeededKey,
    armored: &[u8],
) -> Result<Answer, KeyError> {
    let bad = |what: &str| KeyError::Unusable(format!("the answer {what}"));
    let (msg, _) = Message::from_armor(armored).map_err(|_| bad("is not an OpenPGP message"))?;
    let mut msg = msg
        .decrypt(&Password::empty(), &client.secret)
        .map_err(|_| bad("is not for this key"))?;
    if msg.is_compressed() {
        msg = msg.decompress().map_err(|_| bad("does not decompress"))?;
    }
    if !msg.is_signed() {
        return Err(bad("is not signed"));
    }
    let plaintext = read_limited(&mut msg).map_err(|_| bad("is too large"))?;
    if !server
        .verifiers()
        .into_iter()
        .any(|v| msg.verify(v).is_ok())
    {
        return Err(bad("was not signed by the server's key"));
    }
    serde_json::from_slice(&plaintext).map_err(|e| KeyError::Unusable(e.to_string()))
}

#[cfg(test)]
mod tests;
