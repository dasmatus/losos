//! Credential activation: `TPM2_MakeCredential` done in software, as
//! `tpm2_makecredential --tcti none` does it, and the file the tools keep a
//! credential in.

use alloc::vec::Vec;

use cipher::KeyIvInit;
use hmac::{Hmac, KeyInit, Mac};
use rand_core::CryptoRng;
use sha2::Sha256;

use super::reader::{Reader, Sized2b};
use super::{Algorithm, Key, Public, Tag, TpmError};

/// A secret only one TPM can open, and only with one object loaded: the
/// proof that a gateway's attestation key lives in the TPM whose endorsement
/// key the maker certified.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take, new)]
pub struct Credential {
    /// `TPM2B_ID_OBJECT`.
    id_object: Vec<u8>,
    /// `TPM2B_ENCRYPTED_SECRET`.
    encrypted_secret: Vec<u8>,
}

impl Credential {
    /// `secret` for the object named `name`, for the TPM that holds `ek`.
    /// # Errors
    /// Why the TPM's bytes do not hold.
    /// # Panics
    /// Never: the keys the ciphers are given have the sizes they take.
    pub fn make(
        ek: &Public,
        name: &[u8],
        secret: &[u8],
        rng: &mut impl CryptoRng,
    ) -> Result<Credential, TpmError> {
        let (modulus, exponent) = Self::endorsement_key(ek)?;
        if secret.len() > 32 {
            return Err(TpmError::Crypto("a credential secret is at most 32 bytes"));
        }

        let mut seed = [0u8; 32];
        rng.fill_bytes(&mut seed);
        let public = rsa::PublicKey::new(
            rsa::BoxedUint::from_be_slice_vartime(modulus),
            rsa::BoxedUint::from(exponent),
        )
        .map_err(|_| TpmError::Crypto("the endorsement key is not a usable RSA key"))?;
        let encrypted_seed = public
            .encrypt(
                rng,
                rsa::Oaep::<Sha256>::new_with_label(&b"IDENTITY\0"[..]),
                &seed,
            )
            .map_err(|_| TpmError::Crypto("RSA-OAEP failed"))?;

        let sym_key = Self::kdfa(&seed, "STORAGE", name, 128);
        let mut enc_identity = Sized2b::new(secret).to_vec();
        cfb_mode::Encryptor::<aes::Aes128>::new_from_slices(&sym_key, &[0u8; 16])
            .expect("KDFa gives a 16-byte key")
            .encrypt(&mut enc_identity);

        let hmac_key = Self::kdfa(&seed, "INTEGRITY", &[], 256);
        let mut mac = Hmac::<Sha256>::new_from_slice(&hmac_key).expect("HMAC takes any key");
        mac.update(&enc_identity);
        mac.update(name);
        let outer = mac.finalize().into_bytes();

        let mut id_object = Sized2b::new(&outer).to_vec();
        id_object.extend_from_slice(&enc_identity);
        Ok(Credential {
            id_object: Sized2b::new(&id_object).to_vec(),
            encrypted_secret: Sized2b::new(&encrypted_seed).to_vec(),
        })
    }

    /// The modulus and exponent of `ek`, when it is an endorsement key of
    /// the one kind a credential is made for.
    fn endorsement_key(ek: &Public) -> Result<(&[u8], u32), TpmError> {
        let Key::Rsa {
            modulus,
            exponent,
            symmetric,
            ..
        } = ek.key()
        else {
            return Err(TpmError::Unsupported("an endorsement key that is not RSA"));
        };
        if ek.name_alg() != Algorithm::Sha256.id() {
            return Err(TpmError::Unsupported(
                "an endorsement key not named by SHA-256",
            ));
        }
        if *symmetric != Some((Algorithm::Aes.id(), 128)) {
            return Err(TpmError::Unsupported("an endorsement key without AES-128"));
        }
        Ok((modulus, *exponent))
    }

    /// `KDFa` (TPM 2.0 part 1, 11.4.10.2): SP 800-108 counter mode over
    /// HMAC-SHA-256, with an empty `contextV`. `label` is given without its
    /// terminating NUL, which this adds, as the specification counts it part
    /// of the label.
    pub(super) fn kdfa(key: &[u8], label: &str, context: &[u8], bits: u32) -> Vec<u8> {
        let bytes = usize::try_from(bits.div_ceil(8)).unwrap_or(0);
        let mut out = Vec::with_capacity(bytes + 32);
        let mut counter: u32 = 1;
        while out.len() < bytes {
            let mut mac =
                Hmac::<Sha256>::new_from_slice(key).expect("HMAC takes a key of any length");
            mac.update(&counter.to_be_bytes());
            mac.update(label.as_bytes());
            mac.update(&[0]);
            mac.update(context);
            mac.update(&bits.to_be_bytes());
            out.extend_from_slice(&mac.finalize().into_bytes());
            counter += 1;
        }
        out.truncate(bytes);
        out
    }

    /// The two blobs in the file `tpm2_activatecredential -i` reads.
    #[must_use]
    pub fn to_file(&self) -> Vec<u8> {
        let mut out = Tag::CredentialFile.word().to_be_bytes().to_vec();
        out.extend_from_slice(&Tag::CredentialVersion.word().to_be_bytes());
        out.extend_from_slice(&self.id_object);
        out.extend_from_slice(&self.encrypted_secret);
        out
    }

    /// Split a `tpm2_makecredential -o` file into its two blobs.
    ///
    /// # Errors
    /// Why the TPM's bytes do not hold.
    pub fn from_file(bytes: &[u8]) -> Result<Credential, TpmError> {
        let mut reader = Reader::new(bytes);
        if reader.u32()? != Tag::CredentialFile.word()
            || reader.u32()? != Tag::CredentialVersion.word()
        {
            return Err(TpmError::Malformed("not a credential file"));
        }
        let id_object = Sized2b::new(reader.sized()?).to_vec();
        let encrypted_secret = Sized2b::new(reader.sized()?).to_vec();
        reader.done()?;
        Ok(Credential {
            id_object,
            encrypted_secret,
        })
    }
}
