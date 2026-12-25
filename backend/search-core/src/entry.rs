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
    pub word: String,
    pub places: Vec<Place>,
}

impl Entry {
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
mod tests {
    use super::*;
    use alloc::string::ToString;
    use alloc::vec;

    #[test]
    fn entries_come_back_as_they_were_written() {
        let entries = [
            (
                "a",
                vec![(1, 1), (127, 128), (128, 1), (u32::MAX, u32::MAX)],
            ),
            ("daň", vec![(300, 7)]),
        ];
        let mut bytes = Vec::new();
        for (word, places) in &entries {
            Entry::write(&mut bytes, word, places);
        }
        let cut = bytes[..bytes.len() - 1].to_vec();
        let mut read = Entries::of(bytes);
        for (word, places) in entries {
            let word = word.to_string();
            assert_eq!(read.advance().unwrap(), Some(Entry { word, places }));
        }
        assert_eq!(read.advance().unwrap(), None);

        let mut read = Entries::of(cut);
        assert!(read.advance().is_ok());
        assert!(read.advance().is_err());
    }
}
