//! Codes from an authenticator app (RFC 6238): HMAC-SHA-1, six digits, a
//! new code every 30 seconds, and the step before and after taken too, for
//! a phone whose clock is a little off. A code's step is remembered, so a
//! code that was used once is refused after.

use ring::rand::SecureRandom;

/// The numbers every authenticator app on the box is set up with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    /// Random bytes in a secret (160 bits, as RFC 4226 advises).
    SecretBytes,
    /// Digits in a code.
    Digits,
    /// Seconds in a step.
    Period,
    /// Steps taken before and after the current one.
    Skew,
}

impl Shape {
    /// The number.
    #[must_use]
    pub fn value(self) -> u64 {
        match self {
            Self::SecretBytes => 20,
            Self::Digits => 6,
            Self::Period => 30,
            Self::Skew => 1,
        }
    }
}

/// One person's authenticator app secret.
#[derive(Clone, PartialEq, Eq)]
pub struct Totp {
    secret: Vec<u8>,
}

impl std::fmt::Debug for Totp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Totp(<redacted>)")
    }
}

impl Totp {
    /// A new secret from the system's random source.
    ///
    /// # Errors
    /// When the operating system gives no random bytes.
    pub fn fresh() -> anyhow::Result<Totp> {
        let size = usize::try_from(Shape::SecretBytes.value())?;
        let mut secret = vec![0_u8; size];
        ring::rand::SystemRandom::new()
            .fill(&mut secret)
            .map_err(|_| anyhow::anyhow!("no random bytes for a secret"))?;
        Ok(Totp { secret })
    }

    /// The secret kept as `bytes`.
    #[must_use]
    pub fn from_bytes(bytes: Vec<u8>) -> Totp {
        Totp { secret: bytes }
    }

    /// The raw secret, to be sealed before it is stored.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.secret
    }

    /// The secret as an app takes it typed in: base32, no padding.
    #[must_use]
    pub fn base32(&self) -> String {
        let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
        let mut out = String::with_capacity(self.secret.len() * 8 / 5 + 1);
        let (mut buffer, mut bits) = (0_u32, 0_u32);
        for byte in &self.secret {
            buffer = (buffer << 8) | u32::from(*byte);
            bits += 8;
            while bits >= 5 {
                bits -= 5;
                out.push(char::from(
                    alphabet[usize::try_from((buffer >> bits) & 31).unwrap_or(0)],
                ));
            }
        }
        if bits > 0 {
            let index = usize::try_from((buffer << (5 - bits)) & 31).unwrap_or(0);
            out.push(char::from(alphabet[index]));
        }
        out
    }

    /// The `otpauth://` address a QR code carries, for `account` on `host`.
    #[must_use]
    pub fn uri(&self, account: &str, host: &str) -> String {
        let label = format!("LosOS:{account}@{host}");
        let label =
            percent_encoding::utf8_percent_encode(&label, percent_encoding::NON_ALPHANUMERIC);
        format!(
            "otpauth://totp/{label}?secret={}&issuer=LosOS&algorithm=SHA1&digits={}&period={}",
            self.base32(),
            Shape::Digits.value(),
            Shape::Period.value()
        )
    }

    /// The step `now` (seconds since the epoch) falls in.
    #[must_use]
    pub fn step_of(now: u64) -> u64 {
        now / Shape::Period.value()
    }

    /// RFC 4226's dynamically truncated value for `step`, before it is cut
    /// to a number of digits.
    #[must_use]
    pub fn truncated(&self, step: u64) -> u32 {
        let key = ring::hmac::Key::new(ring::hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY, &self.secret);
        let tag = ring::hmac::sign(&key, &step.to_be_bytes());
        let mac = tag.as_ref();
        let offset = usize::from(mac.last().copied().unwrap_or(0) & 0x0f);
        let mut word = [0_u8; 4];
        word.copy_from_slice(&mac[offset..offset + 4]);
        u32::from_be_bytes(word) & 0x7fff_ffff
    }

    /// The six-digit code for `step`, with its leading zeros.
    #[must_use]
    pub fn code_at(&self, step: u64) -> String {
        let digits = Shape::Digits.value();
        let modulus = 10_u64.pow(u32::try_from(digits).unwrap_or(6));
        let width = usize::try_from(digits).unwrap_or(6);
        format!("{:0width$}", u64::from(self.truncated(step)) % modulus)
    }

    /// The step `code` belongs to at `now`, if it is right and newer than
    /// `used`, the step of the last code taken.
    #[must_use]
    pub fn check(&self, code: &str, now: u64, used: Option<u64>) -> Option<u64> {
        let code = code.trim();
        let shaped = u64::try_from(code.len()).is_ok_and(|len| len == Shape::Digits.value())
            && code.bytes().all(|b| b.is_ascii_digit());
        if !shaped {
            return None;
        }
        let current = Self::step_of(now);
        let skew = Shape::Skew.value();
        let mut found = None;
        for step in current.saturating_sub(skew)..=current.saturating_add(skew) {
            let same = Self::same(self.code_at(step).as_bytes(), code.as_bytes());
            if same && used.is_none_or(|last| step > last) && found.is_none() {
                found = Some(step);
            }
        }
        found
    }

    /// Whether two codes are equal, looking at every byte whatever differs.
    fn same(left: &[u8], right: &[u8]) -> bool {
        left.len() == right.len()
            && left
                .iter()
                .zip(right)
                .fold(0_u8, |diff, (one, other)| diff | (one ^ other))
                == 0
    }
}
