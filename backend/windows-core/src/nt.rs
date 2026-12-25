//! The NT hash, which is all NTLM can check a password against.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

/// The NT hash of a password: MD4 of it in UTF-16LE. Written in upper-case
/// hex, as Samba writes it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct NtHash([u8; 16]);

impl NtHash {
    #[must_use]
    pub fn of(password: &str) -> Self {
        let bytes: Vec<u8> = password.encode_utf16().flat_map(u16::to_le_bytes).collect();
        Self(Md4::digest(&bytes))
    }

    /// As Samba's password file has it.
    #[must_use]
    pub fn hex(&self) -> String {
        alloc::format!("{self}")
    }
}

impl fmt::Display for NtHash {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|byte| write!(out, "{byte:02X}"))
    }
}

/// MD4 (RFC 1320). Here only because NTLM is built on it; nothing else on
/// the box may use it.
struct Md4([u32; 4]);

impl Md4 {
    fn digest(input: &[u8]) -> [u8; 16] {
        let mut padded = input.to_vec();
        padded.push(0x80);
        while padded.len() % 64 != 56 {
            padded.push(0);
        }
        let bits = (input.len() as u64).wrapping_mul(8);
        padded.extend_from_slice(&bits.to_le_bytes());

        let mut state = Self([0x6745_2301, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476]);
        for block in padded.as_chunks::<64>().0 {
            state.take(block);
        }
        let mut digest = [0; 16];
        for (bytes, word) in digest.as_chunks_mut::<4>().0.iter_mut().zip(state.0) {
            *bytes = word.to_le_bytes();
        }
        digest
    }

    fn take(&mut self, block: &[u8; 64]) {
        let mut words = [0; 16];
        for (word, bytes) in words.iter_mut().zip(block.as_chunks::<4>().0) {
            *word = u32::from_le_bytes(*bytes);
        }
        let mut turning = self.0;
        for round in [Round::Choose, Round::Majority, Round::Parity] {
            for (index, turn) in round.order().into_iter().zip(round.turns().iter().cycle()) {
                let [first, second, third, fourth] = turning;
                let turned = first
                    .wrapping_add(round.mix(second, third, fourth))
                    .wrapping_add(words[index])
                    .wrapping_add(round.constant())
                    .rotate_left(*turn);
                turning = [fourth, turned, second, third];
            }
        }
        for (word, turned) in self.0.iter_mut().zip(turning) {
            *word = word.wrapping_add(turned);
        }
    }
}

/// One of MD4's three rounds of sixteen steps.
#[derive(Clone, Copy)]
enum Round {
    Choose,
    Majority,
    Parity,
}

impl Round {
    fn mix(self, one: u32, two: u32, three: u32) -> u32 {
        match self {
            Self::Choose => (one & two) | (!one & three),
            Self::Majority => (one & two) | (one & three) | (two & three),
            Self::Parity => one ^ two ^ three,
        }
    }

    fn constant(self) -> u32 {
        match self {
            Self::Choose => 0,
            Self::Majority => 0x5a82_7999,
            Self::Parity => 0x6ed9_eba1,
        }
    }

    /// The word of the block each step takes.
    fn order(self) -> [usize; 16] {
        match self {
            Self::Choose => [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15],
            Self::Majority => [0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 10, 14, 3, 7, 11, 15],
            Self::Parity => [0, 8, 4, 12, 2, 10, 6, 14, 1, 9, 5, 13, 3, 11, 7, 15],
        }
    }

    /// How far each step rotates, over and over.
    fn turns(self) -> &'static [u32; 4] {
        match self {
            Self::Choose => &[3, 7, 11, 19],
            Self::Majority => &[3, 5, 9, 13],
            Self::Parity => &[3, 9, 11, 15],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn md4_matches_rfc_1320() {
        for (input, want) in [
            ("", "31D6CFE0D16AE931B73C59D7E0C089C0"),
            ("a", "BDE52CB31DE33E46245E05FBDBD6FB24"),
            ("abc", "A448017AAF21D8525FC10AE87AA6729D"),
            ("message digest", "D9130A8164549FE818874806E1C7014B"),
            (
                "12345678901234567890123456789012345678901234567890123456789012345678901234567890",
                "E33B4DDC9C38F2199C3E7B164FCC0536",
            ),
        ] {
            let digest = NtHash(Md4::digest(input.as_bytes()));
            assert_eq!(digest.hex(), want, "{input:?}");
        }
    }

    #[test]
    fn nt_hash_is_md4_of_utf16() {
        // The value Samba's own `smbpasswd` writes for "password".
        assert_eq!(
            NtHash::of("password").hex(),
            "8846F7EAEE8FB117AD06BDD830B7586C"
        );
    }
}
