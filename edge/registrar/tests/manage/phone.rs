//! An authenticator app that has the secret typed in.

use losos_sign_in_core::factor::totp::Totp;

pub(super) struct Phone(Totp);

impl Phone {
    /// From the secret's base32, as the page shows it.
    pub(super) fn with(secret: &str) -> Phone {
        let alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
        let (mut bytes, mut buffer, mut bits) = (Vec::new(), 0_u32, 0);
        for letter in secret.chars() {
            let value = alphabet.find(letter).expect("base32");
            buffer = (buffer << 5) | u32::try_from(value).unwrap();
            bits += 5;
            if bits >= 8 {
                bits -= 8;
                bytes.push(u8::try_from((buffer >> bits) & 0xff).unwrap());
            }
        }
        Phone(Totp::from_bytes(bytes))
    }

    /// The code it shows now.
    pub(super) fn code(&self) -> String {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap();
        self.0.code_at(Totp::step_of(now.as_secs()))
    }
}
