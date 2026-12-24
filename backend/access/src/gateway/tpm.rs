//! The TPM 2.0 structures a box reads from a gateway, and the one it writes.
//!
//! Everything here is the TPM's own wire format (big-endian, sized
//! buffers), parsed by hand: four structures and one command's worth of
//! cryptography do not justify a TSS. The box never talks to a TPM. It reads
//! what the gateway's TPM produced ([`Public`], [`Attest`], [`Signature`]),
//! and makes the one input the gateway's TPM has to decrypt
//! ([`make_credential`]), which is `TPM2_MakeCredential` done in software, as
//! `tpm2_makecredential --tcti none` does it.

use losos_access_core::gateway::tpm::{
    Algorithm, Credential, Curve, KeyAttribute, Pcr, QuoteSignature, Tag,
};
pub use losos_access_core::gateway::tpm::{Attest, Key, Public, TpmError};
use rand::CryptoRng;

pub const ALG_RSA: u16 = Algorithm::Rsa.id();
pub const ALG_AES: u16 = Algorithm::Aes.id();
pub const ALG_SHA256: u16 = Algorithm::Sha256.id();
pub const ALG_NULL: u16 = Algorithm::Null.id();
pub const ALG_ECDSA: u16 = Algorithm::Ecdsa.id();
pub const ALG_ECC: u16 = Algorithm::Ecc.id();
pub const ALG_CFB: u16 = Algorithm::Cfb.id();
pub const ECC_NIST_P256: u16 = Curve::NistP256.id();

/// `TPM_GENERATED_VALUE`: the first word of anything the TPM itself made.
pub const GENERATED: u32 = Tag::Generated.word();
pub const ST_ATTEST_QUOTE: u16 = Tag::attest_quote();

pub const FIXED_TPM: u32 = KeyAttribute::FixedTpm.bit();
pub const FIXED_PARENT: u32 = KeyAttribute::FixedParent.bit();
pub const SENSITIVE_DATA_ORIGIN: u32 = KeyAttribute::SensitiveDataOrigin.bit();
pub const RESTRICTED: u32 = KeyAttribute::Restricted.bit();
pub const DECRYPT: u32 = KeyAttribute::Decrypt.bit();
pub const SIGN: u32 = KeyAttribute::Sign.bit();

/// What an attestation key must be: born in this TPM, never leaving it, and
/// restricted to signing what the TPM itself produced.
pub const AK_ATTRIBUTES: u32 = KeyAttribute::attestation_key();

/// Is `ak` an attestation key: a restricted P-256 ECDSA signing key with
/// SHA-256, fixed to its TPM.
///
/// # Errors
/// Why the TPM's bytes do not hold.
pub fn check_ak(ak: &Public) -> Result<(), TpmError> {
    ak.check_attestation_key()
}

/// A credential for the object named `name`, readable only by the TPM that
/// holds `ek` ([`Credential::make`]):
/// `(TPM2B_ID_OBJECT, TPM2B_ENCRYPTED_SECRET)`.
///
/// # Errors
/// Why the TPM's bytes do not hold.
pub fn make_credential(
    ek: &Public,
    name: &[u8],
    secret: &[u8],
    rng: &mut impl CryptoRng,
) -> Result<(Vec<u8>, Vec<u8>), TpmError> {
    let made = Credential::make(ek, name, secret, rng)?;
    Ok((made.id_object, made.encrypted_secret))
}

/// The two blobs in the file `tpm2_activatecredential -i` reads.
#[must_use]
pub fn credential_file(id_object: &[u8], encrypted_secret: &[u8]) -> Vec<u8> {
    Credential {
        id_object: id_object.to_vec(),
        encrypted_secret: encrypted_secret.to_vec(),
    }
    .to_file()
}

/// Split a `tpm2_makecredential -o` file into its two blobs.
///
/// # Errors
/// Why the TPM's bytes do not hold.
pub fn parse_credential_file(bytes: &[u8]) -> Result<(Vec<u8>, Vec<u8>), TpmError> {
    let read = Credential::from_file(bytes)?;
    Ok((read.id_object, read.encrypted_secret))
}

/// A `TPMT_SIGNATURE` made with ECDSA over SHA-256: `r` and `s`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    pub r: Vec<u8>,
    pub s: Vec<u8>,
}

impl Signature {
    /// Read a `TPMT_SIGNATURE`.
    ///
    /// # Errors
    /// Why the TPM's bytes do not hold.
    pub fn parse(bytes: &[u8]) -> Result<Signature, TpmError> {
        let (r, s) = QuoteSignature::parse(bytes)?.scalars;
        Ok(Signature { r, s })
    }
}

/// Check that `ak` signed `attest`. The attestation key's shape is checked
/// separately ([`check_ak`]).
///
/// # Errors
/// Why the TPM's bytes do not hold.
pub fn verify_quote(ak: &Public, attest: &[u8], sig: &Signature) -> Result<(), TpmError> {
    QuoteSignature {
        scalars: (sig.r.clone(), sig.s.clone()),
    }
    .verify(ak, attest)
}

/// One PCR extend in the SHA-256 bank.
#[must_use]
pub fn extend(pcr: &[u8; 32], digest: &[u8]) -> [u8; 32] {
    Pcr(*pcr).extend(digest).0
}

/// The digest a quote carries over `values`, in index order.
#[must_use]
pub fn pcr_digest(values: &[[u8; 32]]) -> [u8; 32] {
    Pcr::quoted(values)
}
