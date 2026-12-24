//! The client's half of a call, as far as it needs no key: what the owner's
//! exported key must look like, and why it or an answer is not believed.

/// Why a key cannot be the owner's key.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum UserKeyError {
    #[error("that is not an ASCII-armoured OpenPGP key")]
    NotArmoured,
    #[error("that is a public key; the secret key is needed")]
    NotSecret,
    #[error("this key cannot sign")]
    CannotSign,
    #[error("this key has no encryption subkey")]
    NoEncryption,
    #[error("that passphrase does not unlock the key")]
    WrongPassphrase,
}

/// The text of a key, armoured as gpg exports it.
pub struct ArmouredKey<'a>(pub &'a str);

impl<'a> ArmouredKey<'a> {
    /// The text from its first line on, when that line opens a secret key.
    ///
    /// # Errors
    /// It is a public key, or no armoured key at all.
    pub fn secret(&self) -> Result<&'a str, UserKeyError> {
        let trimmed = self.0.trim_start();
        if trimmed.starts_with("-----BEGIN PGP PUBLIC KEY BLOCK-----") {
            return Err(UserKeyError::NotSecret);
        }
        if !trimmed.starts_with("-----BEGIN PGP PRIVATE KEY BLOCK-----") {
            return Err(UserKeyError::NotArmoured);
        }
        Ok(trimmed)
    }
}

/// Why an answer was not believed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AnswerError {
    #[error("the answer could not be decrypted with this key")]
    NotForUs,
    #[error("the answer was not signed by the pinned host key")]
    BadSignature,
    #[error("the answer is not a terminal answer")]
    NotAnswer,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_armoured_secret_key_is_read() {
        let secret = "-----BEGIN PGP PRIVATE KEY BLOCK-----\nx";
        assert_eq!(ArmouredKey("\n -").secret(), Err(UserKeyError::NotArmoured));
        assert_eq!(
            ArmouredKey(&alloc::format!("\n{secret}")).secret(),
            Ok(secret)
        );
        assert_eq!(
            ArmouredKey("-----BEGIN PGP PUBLIC KEY BLOCK-----").secret(),
            Err(UserKeyError::NotSecret)
        );
    }
}
