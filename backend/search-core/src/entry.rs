//! A word and the files it stands in, as bytes: lengths and numbers in as
//! few bytes as they need, and each file as its distance from the one before.

use alloc::string::String;
use alloc::vec::Vec;
use anyhow::Context;

/// Seven bits of a number in each byte, and one that says more follow.
#[derive(Debug, Clone, Copy)]
enum Byte {
    Bits = 7,
    More = 0x80,
}

/// The number of a file, and how often a word stands in it.
pub type Place = (u32, u32);

/// One word with the files it stands in, lowest number first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    word: String,
    places: Vec<Place>,
}

impl Entry {
    #[must_use]
    pub fn new(word: String, places: Vec<Place>) -> Self {
        Self { word, places }
    }

    #[must_use]
    pub fn word(&self) -> &str {
        &self.word
    }

    /// The word, and the files it stands in.
    #[must_use]
    pub fn into_parts(self) -> (String, Vec<Place>) {
        (self.word, self.places)
    }

    /// Add `word` and its places to the end of `bytes`.
    pub fn write(bytes: &mut Vec<u8>, word: &str, places: &[Place]) {
        Self::number(bytes, word.len() as u64);
        bytes.extend_from_slice(word.as_bytes());
        Self::number(bytes, places.len() as u64);
        let mut before = 0;
        for (file, hits) in places {
            Self::number(bytes, u64::from(file - before));
            Self::number(bytes, u64::from(*hits));
            before = *file;
        }
    }

    fn number(bytes: &mut Vec<u8>, mut number: u64) {
        let more = Byte::More as u8;
        while number >= u64::from(more) {
            bytes.push(number.to_le_bytes()[0] | more);
            number >>= Byte::Bits as u32;
        }
        bytes.push(number.to_le_bytes()[0]);
    }
}

/// The entries of one block, first to last.
#[derive(Default)]
pub struct Entries {
    bytes: Vec<u8>,
    at: usize,
}

impl Entries {
    #[must_use]
    pub fn of(bytes: Vec<u8>) -> Self {
        Self { bytes, at: 0 }
    }

    /// The next entry, or None at the end of the block.
    /// # Errors
    /// When the block is not one [`Entry::write`] made.
    pub fn advance(&mut self) -> anyhow::Result<Option<Entry>> {
        if self.at == self.bytes.len() {
            return Ok(None);
        }
        let end = usize::try_from(self.number()?)?.saturating_add(self.at);
        let word = self.bytes.get(self.at..end).context("a word is cut off")?;
        let word = String::from_utf8(word.to_vec())?;
        self.at = end;
        let count = self.number()?;
        let mut places = Vec::new();
        let mut file = 0_u32;
        for _ in 0..count {
            file = file.saturating_add(u32::try_from(self.number()?)?);
            places.push((file, u32::try_from(self.number()?)?));
        }
        Ok(Some(Entry { word, places }))
    }

    fn number(&mut self) -> anyhow::Result<u64> {
        let mut number = 0;
        for place in (0..u64::BITS).step_by(Byte::Bits as usize) {
            let byte = *self.bytes.get(self.at).context("a number is cut off")?;
            self.at += 1;
            number |= u64::from(byte & !(Byte::More as u8)) << place;
            if byte < Byte::More as u8 {
                return Ok(number);
            }
        }
        anyhow::bail!("a number is too long")
    }
}

#[cfg(test)]
mod tests;
