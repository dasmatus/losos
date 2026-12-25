//! How the edge's door and a box's worker prove they know the same secret,
//! before the first frame. Nobody ever sends the secret.

use alloc::string::String;
use core::fmt::{self, Write as _};

use hmac::{Hmac, KeyInit as _, Mac as _};
use sha2::Sha256;

use crate::Broken;

/// The secret of one box's worker, made from the box's proxy token.
#[derive(Clone)]
pub struct Secret([u8; 32]);

/// Its value never lands in a log.
impl fmt::Debug for Secret {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("Secret")
    }
}

impl Secret {
    /// The secret of the box with this proxy token. Edge and box both hold
    /// the token; the machine gets only this.
    ///
    /// # Errors
    /// The token is empty, which would be a secret everyone knows.
    pub fn of_token(token: &str) -> Result<Self, Broken> {
        // A token read from a file may bring its line end along.
        let token = token.trim();
        if token.is_empty() {
            return Err(Broken::Unproven);
        }
        let mac = Self::mac(token.as_bytes(), &[b"losos-t3code-worker-v1"]);
        let mac = mac.ok_or(Broken::Unproven)?;
        Ok(Self(mac.finalize().into_bytes().into()))
    }

    /// Read the 64 hex digits the machine is given.
    ///
    /// # Errors
    /// They are not that.
    pub fn read(text: &str) -> Result<Self, Broken> {
        let digits = text.trim().as_bytes();
        let mut secret = [0; 32];
        if digits.len() != 64 {
            return Err(Broken::Unproven);
        }
        for (byte, pair) in secret.iter_mut().zip(digits.chunks(2)) {
            let pair = core::str::from_utf8(pair).map_err(|_| Broken::Unproven)?;
            *byte = u8::from_str_radix(pair, 16).map_err(|_| Broken::Unproven)?;
        }
        Ok(Self(secret))
    }

    /// The same as 64 hex digits, for the file the machine is given.
    #[must_use]
    pub fn hex(&self) -> String {
        let mut text = String::new();
        for byte in self.0 {
            let _ = write!(text, "{byte:02x}");
        }
        text
    }

    fn mac(key: &[u8], parts: &[&[u8]]) -> Option<Hmac<Sha256>> {
        // HMAC takes a key of any length.
        let mut mac = Hmac::<Sha256>::new_from_slice(key).ok()?;
        for part in parts {
            mac.update(part);
        }
        Some(mac)
    }

    fn proof(&self, who: &[u8], door: &[u8; 32], worker: &[u8; 32]) -> Option<Hmac<Sha256>> {
        Self::mac(&self.0, &[who, door, worker])
    }

    fn sign(&self, who: &[u8], door: &[u8; 32], worker: &[u8; 32]) -> [u8; 32] {
        self.proof(who, door, worker)
            .map_or([0; 32], |mac| mac.finalize().into_bytes().into())
    }

    /// Compared in constant time.
    fn check(
        &self,
        who: &[u8],
        door: &[u8; 32],
        worker: &[u8; 32],
        proof: &[u8; 32],
    ) -> Result<(), Broken> {
        self.proof(who, door, worker)
            .and_then(|mac| mac.verify_slice(proof).ok())
            .ok_or(Broken::Unproven)
    }
}

/// The door's half. It speaks first, with 32 random bytes.
pub struct DoorSide {
    secret: Secret,
    nonce: [u8; 32],
}

impl DoorSide {
    /// Begin with a nonce that was never used before.
    #[must_use]
    pub fn new(secret: Secret, nonce: [u8; 32]) -> Self {
        Self { secret, nonce }
    }

    /// The first 32 bytes to send.
    #[must_use]
    pub fn hello(&self) -> [u8; 32] {
        self.nonce
    }

    /// Check the worker's 64 bytes and answer with the last 32. The frames
    /// follow right after them.
    ///
    /// # Errors
    /// The worker does not know the secret.
    pub fn answer(&self, reply: &[u8; 64]) -> Result<[u8; 32], Broken> {
        let (nonce, proof) = reply.split_at(32);
        let nonce = nonce.try_into().map_err(|_| Broken::Unproven)?;
        let proof = proof.try_into().map_err(|_| Broken::Unproven)?;
        self.secret.check(b"worker", &self.nonce, nonce, proof)?;
        Ok(self.secret.sign(b"door", &self.nonce, nonce))
    }
}

/// The worker's half.
pub struct WorkerSide {
    secret: Secret,
    door: [u8; 32],
    nonce: [u8; 32],
}

impl WorkerSide {
    /// Begin with the door's 32 bytes and a nonce of one's own.
    #[must_use]
    pub fn new(secret: Secret, hello: [u8; 32], nonce: [u8; 32]) -> Self {
        Self {
            secret,
            door: hello,
            nonce,
        }
    }

    /// The 64 bytes to answer: the nonce and the proof.
    #[must_use]
    pub fn reply(&self) -> [u8; 64] {
        let mut reply = [0; 64];
        reply[..32].copy_from_slice(&self.nonce);
        reply[32..].copy_from_slice(&self.secret.sign(b"worker", &self.door, &self.nonce));
        reply
    }

    /// Check the door's last 32 bytes.
    ///
    /// # Errors
    /// The door does not know the secret.
    pub fn check(&self, proof: &[u8; 32]) -> Result<(), Broken> {
        self.secret.check(b"door", &self.door, &self.nonce, proof)
    }
}
