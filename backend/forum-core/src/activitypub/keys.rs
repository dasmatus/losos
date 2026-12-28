use crate::error::{Error, Result};
use alloc::{
    format,
    string::{String, ToString},
};
use rsa::{
    pkcs8::{EncodePrivateKey, EncodePublicKey, LineEnding},
    rand_core::CryptoRng,
    PrivateKey, PublicKey,
};

/// The key pair a person's blog signs with.
pub struct Keys;

impl Keys {
    /// A new key pair for a person, as PEM (public SPKI, private PKCS#8).
    /// # Errors
    /// When no key can be made or written out.
    pub fn make<Random: CryptoRng + ?Sized>(random: &mut Random) -> Result<(String, String)> {
        let private = PrivateKey::new(random, 2048)
            .map_err(|error| Error::Store(format!("no key: {error}")))?;
        let public = PublicKey::from(&private)
            .to_public_key_pem(LineEnding::LF)
            .map_err(|error| Error::Store(error.to_string()))?;
        let private = private
            .to_pkcs8_pem(LineEnding::LF)
            .map_err(|error| Error::Store(error.to_string()))?
            .to_string();
        Ok((public, private))
    }
}
