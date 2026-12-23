//! The options a volume is asked for with (`--opt`, `driver_opts`).

use std::collections::HashMap;

use anyhow::{bail, ensure, Context as _};

use crate::block::Size;
use crate::record::Record;

/// How big a volume is and how many copies it has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    /// `None` when not asked for: 10 GiB for a new volume.
    pub blocks: Option<u64>,
    /// `None` when not asked for: three for a new volume.
    pub copies: Option<usize>,
}

impl Options {
    /// # Errors
    /// An option nobody knows, or a value that is none.
    pub fn parse(given: &HashMap<String, String>) -> anyhow::Result<Self> {
        let mut options = Self {
            blocks: None,
            copies: None,
        };
        for (name, value) in given {
            match name.as_str() {
                "size" => options.blocks = Some(Self::blocks(value)?),
                "copies" => {
                    let copies = value.parse().ok().filter(|count| (1..=5).contains(count));
                    options.copies = Some(copies.context("copies is a number from 1 to 5")?);
                }
                other => bail!("no option {other}: a volume takes size and copies"),
            }
        }
        Ok(options)
    }

    /// # Errors
    /// The volume `there` is not as asked for.
    pub(crate) fn suit(&self, name: &str, there: &Record) -> anyhow::Result<()> {
        ensure!(
            self.blocks.is_none_or(|blocks| blocks == there.blocks),
            "{name} exists with another size"
        );
        ensure!(
            self.copies.is_none_or(|copies| copies == there.boxes.len()),
            "{name} exists with {} copies",
            there.boxes.len()
        );
        Ok(())
    }

    #[must_use]
    pub fn new_blocks(&self) -> u64 {
        self.blocks
            .unwrap_or(10 * 1024 * 1024 * 1024 / Size::Block as u64)
    }

    #[must_use]
    pub fn new_copies(&self) -> usize {
        self.copies.unwrap_or(3)
    }

    /// `64M`, `10G`, `10GiB`, `1T`: powers of 1024, from 64 MiB to 4 TiB.
    fn blocks(text: &str) -> anyhow::Result<u64> {
        let digits = text.trim_end_matches(|letter: char| letter.is_ascii_alphabetic());
        let shift = match text[digits.len()..].to_ascii_lowercase().as_str() {
            "m" | "mb" | "mib" => 20,
            "g" | "gb" | "gib" => 30,
            "t" | "tb" | "tib" => 40,
            _ => bail!("size is a number with M, G or T, such as 10G"),
        };
        let count: u64 = digits.parse().context("size is a number, such as 10G")?;
        let bytes = count.saturating_mul(1 << shift);
        ensure!(
            (64 << 20..=4 << 40).contains(&bytes),
            "size is from 64M to 4T"
        );
        Ok(bytes / Size::Block as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::Options;
    use std::collections::HashMap;

    fn parse(name: &str, value: &str) -> anyhow::Result<Options> {
        Options::parse(&HashMap::from([(name.to_string(), value.to_string())]))
    }

    #[test]
    fn sizes_and_copies_are_read() {
        assert_eq!(parse("size", "64M").expect("size").new_blocks(), 16_384);
        assert_eq!(parse("size", "1GiB").expect("size").new_blocks(), 262_144);
        assert_eq!(parse("copies", "5").expect("copies").new_copies(), 5);
        let usual = Options::parse(&HashMap::new()).expect("none");
        assert_eq!((usual.new_blocks(), usual.new_copies()), (2_621_440, 3));
    }

    #[test]
    fn what_makes_no_sense_is_refused() {
        for (name, value) in [
            ("size", "10"),
            ("size", "G"),
            ("size", "1M"),
            ("size", "99999999T"),
            ("copies", "0"),
            ("copies", "6"),
            ("color", "red"),
        ] {
            assert!(parse(name, value).is_err(), "{name}={value}");
        }
    }
}
