//! The frames of an open link, sealed with AES-256-GCM under keys only
//! the two boxes can make: the hybrid KEM secret and the transcript's
//! hash. Each direction has its own key and counts its own frames, so a
//! frame cannot be replayed, reordered, dropped unnoticed or reflected.

use aws_lc_rs::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM};
use losos_hivemind::Error;

/// Which way a key seals.
#[derive(Debug, Clone, Copy)]
enum Way {
    DiallerToAnswerer,
    AnswererToDialler,
}

/// One direction: its key and how many frames it has carried.
struct Half {
    key: LessSafeKey,
    count: u64,
}

/// Both directions of one link, from this box's side.
pub struct Channel {
    send: Half,
    recv: Half,
}

impl Way {
    fn label(self) -> &'static str {
        match self {
            Self::DiallerToAnswerer => "losos hivemind 2026-12 link dialler to answerer",
            Self::AnswererToDialler => "losos hivemind 2026-12 link answerer to dialler",
        }
    }

    fn half(self, secret: &[u8; 32], digest: &[u8; 32]) -> Result<Half, Error> {
        let mut kdf = blake3::Hasher::new_derive_key(self.label());
        kdf.update(secret);
        kdf.update(digest);
        let key = UnboundKey::new(&AES_256_GCM, kdf.finalize().as_bytes())
            .map_err(|_| Error::Unsealed)?;
        Ok(Half {
            key: LessSafeKey::new(key),
            count: 0,
        })
    }
}

impl Half {
    fn nonce(&self) -> Nonce {
        let mut bytes = [0u8; 12];
        bytes[4..].copy_from_slice(&self.count.to_be_bytes());
        Nonce::assume_unique_for_key(bytes)
    }

    /// Count one frame; a frame that does not open is not counted.
    fn step(&mut self) -> Result<(), Error> {
        self.count = self.count.checked_add(1).ok_or(Error::Unsealed)?;
        Ok(())
    }
}

impl Channel {
    /// The channel of one link; `dialler` says which side this box is.
    ///
    /// # Errors
    /// [`Error::Unsealed`] when the library refuses a key.
    pub fn new(secret: &[u8; 32], digest: &[u8; 32], dialler: bool) -> Result<Self, Error> {
        let out = Way::DiallerToAnswerer.half(secret, digest)?;
        let back = Way::AnswererToDialler.half(secret, digest)?;
        let (send, recv) = if dialler { (out, back) } else { (back, out) };
        Ok(Self { send, recv })
    }

    /// # Errors
    /// [`Error::Unsealed`] when sealing fails or the count runs out.
    pub fn seal(&mut self, plain: &[u8]) -> Result<Vec<u8>, Error> {
        let nonce = self.send.nonce();
        self.send.step()?;
        let mut buf = plain.to_vec();
        self.send
            .key
            .seal_in_place_append_tag(nonce, Aad::empty(), &mut buf)
            .map_err(|_| Error::Unsealed)?;
        Ok(buf)
    }

    /// # Errors
    /// [`Error::Unsealed`] when the frame is not the next one sealed by
    /// the other side.
    pub fn open(&mut self, sealed: &[u8]) -> Result<Vec<u8>, Error> {
        let mut buf = sealed.to_vec();
        let len = self
            .recv
            .key
            .open_in_place(self.recv.nonce(), Aad::empty(), &mut buf)
            .map_err(|_| Error::Unsealed)?
            .len();
        self.recv.step()?;
        buf.truncate(len);
        Ok(buf)
    }
}

#[cfg(test)]
mod tests;
