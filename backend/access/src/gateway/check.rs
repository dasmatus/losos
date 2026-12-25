//! What a box asks a gateway, and how it judges the answers.
//!
//! Two round trips. `GET /passport?nonce=N` brings the gateway's settings
//! (the passport and the fee addresses, as the exact text the gateway
//! measured into PCR 15 when it booted), a signature over the nonce by the
//! gateway's Ed25519 key, and its TPM's endorsement and attestation keys
//! ([`Hello`]). [`introduce`] checks everything that needs no TPM: the
//! passport, the URL, the nonce signature, the fees, the maker's
//! certificate. Then [`challenge`] makes a credential only that TPM can
//! open, and `POST /passport/attest` brings back the opened secret, a quote
//! over PCRs 4, 11 and 15 bound to the nonce and the edge key, and the
//! firmware's event log ([`AttestAnswer`]). [`judge`] decides.
//!
//! A [`Refusal`] says why a gateway is not trusted, and
//! [`Refusal::tampered`] whether that is proof of tampering, which disables
//! the gateway on the box for good, or only something the box does not know
//! (an image it has no measurements for, a TPM maker it has no root for, a
//! fee address that differs from the ones it ships), which it may learn later.

use std::collections::BTreeMap;

pub use losos_access_core::gateway::check::{
    Anchors, AttestAnswer, AttestRequest, Challenge, EdgeSettings, Fees, Hello, Image, Introduced,
    MarketSettings, PassportFields, Refusal, Settings, TpmIdentity, Verdict,
};
use losos_access_core::gateway::check::{Asked, FeeShare, Measured};
use losos_access_core::gateway::ekcert::Certificate;
use rand::CryptoRng;

use super::passport;

/// The share of a sale each side gets, in basis points: 2% to LosOS, 2% to
/// the gateway's owner. A gateway whose settings say anything else is not
/// trusted.
pub const LOSOS_BPS: u32 = FeeShare::Losos.basis_points();
pub const OWNER_BPS: u32 = FeeShare::Owner.basis_points();
/// The PCRs quoted, in index order.
pub const PCRS: [u8; 3] = Measured::pcrs();

/// Certificates from a PEM bundle ([`Anchors::certificates`]).
#[must_use]
pub fn roots_from_pem(text: &str) -> Vec<Certificate> {
    Anchors::certificates(text)
}

/// What the gateway signs with its Ed25519 key to show it holds it, and
/// which TLS key its front door presents.
#[must_use]
pub fn nonce_message(nonce: &str, tls_key: &str) -> String {
    Hello::nonce_message(nonce, tls_key)
}

/// The qualifying data of the quote: binds it to this box's nonce and to
/// the edge key the passport names.
#[must_use]
pub fn qualifying_data(nonce: &str, edge_key: &str) -> [u8; 32] {
    Measured::qualifying_data(nonce, edge_key)
}

/// The value PCR 15 holds on an untouched gateway: one extend, with the
/// settings file's SHA-256, from zero.
#[must_use]
pub fn expected_pcr15(settings: &str) -> [u8; 32] {
    Measured::expected_pcr15(settings)
}

/// The fee settings against what the box ships.
///
/// # Errors
/// Why the gateway is not trusted.
pub fn check_fees(
    fees: &Fees,
    owner: &BTreeMap<String, String>,
    ours: &BTreeMap<String, String>,
) -> Result<(), Refusal> {
    fees.check(owner, ours)
}

/// Check what the gateway said about itself in [`Hello`], for the URL the
/// box asked and the nonce it sent.
///
/// # Errors
/// Why the gateway is not trusted.
pub fn introduce(
    url: &str,
    nonce: &str,
    hello: &Hello,
    anchors: &Anchors,
    now: i64,
) -> Result<Introduced, Refusal> {
    Introduced::check(Asked::new(url, nonce), hello, anchors, |named| {
        passport::verify(named.statement(), named.signature(), named.key(), now)
    })
}

/// Make the credential for [`AttestRequest`]: only the TPM holding the
/// endorsement key, with the attestation key loaded, can open it.
///
/// # Errors
/// Why the gateway is not trusted.
pub fn challenge(
    intro: &Introduced,
    nonce: &str,
    rng: &mut impl CryptoRng,
) -> Result<(Challenge, AttestRequest), Refusal> {
    intro.challenge(nonce, rng)
}

/// Judge the answer to the challenge ([`Introduced::judge`]).
///
/// # Errors
/// Why the gateway is not trusted.
pub fn judge(
    intro: &Introduced,
    nonce: &str,
    challenge: &Challenge,
    answer: &AttestAnswer,
    ak_public: &str,
    anchors: &Anchors,
) -> Result<Verdict, Refusal> {
    intro.judge(nonce, challenge, answer, ak_public, anchors)
}

#[cfg(test)]
mod tests;
