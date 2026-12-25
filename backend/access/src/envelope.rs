//! One call, sealed both ways: the request signed by the owner's key and
//! encrypted to the server's, the answer signed by the server and encrypted
//! back to the owner. `docs/terminal-access.md` is the contract.

mod seal;

pub use seal::Seal;
use std::io::Read;
use std::sync::{Mutex, PoisonError};

pub use losos_access_core::envelope::Refusal;
use losos_access_core::envelope::{Claims, NonceWindow, Span};
use pgp::composed::Message;
use pgp::types::Password;
use serde::{Deserialize, Serialize};

use crate::keys::{HostKey, KeyError, Keyring, SeededKey};

/// How far a request's `ts` may be from the server's clock.
pub const MAX_SKEW_SECS: i64 = Span::Skew.secs();
/// How long a nonce is remembered: twice the skew, so a request cannot be
/// replayed while its `ts` still passes.
pub const REPLAY_SECS: i64 = Span::Replay.secs();
/// The largest plaintext either side accepts. Settings, an apply body and
/// the option document all fit with room to spare.
const MAX_PLAINTEXT: u64 = 1 << 20;

/// What the client asked for, inside the envelope.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(host, token, method, path, nonce, body), edit(body), build)]
pub struct Request {
    v: u32,
    /// The fingerprint of the server's key the client pinned.
    host: String,
    token: String,
    method: String,
    path: String,
    ts: i64,
    nonce: String,
    #[serde(default)]
    body: serde_json::Value,
}

impl Request {
    fn claims(&self) -> Claims<'_> {
        Claims::build()
            .version(self.v)
            .host(&self.host)
            .sent(self.ts)
            .nonce(&self.nonce)
            .done()
    }
}

/// A request that decrypted, verified and is fresh.
#[derive(Debug, losos_fields::Fields)]
#[fields(get, new)]
pub struct Opened {
    /// The seeded key that signed it.
    signer: SeededKey,
    request: Request,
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
        .decrypt(&Password::empty(), host.secret())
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
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, edit(body), take(body))]
pub struct Answer {
    v: u32,
    nonce: String,
    status: u16,
    body: serde_json::Value,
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
        .decrypt(&Password::empty(), client.secret())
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
