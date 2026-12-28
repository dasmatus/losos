//! What BIFF8 is made of: records, strings and packed numbers.

use super::bytes::Le;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde_json::Value;

/// One record: its id and its data.
#[derive(losos_fields::Fields)]
#[fields(get(data), copy(id), new)]
pub struct Record<'a> {
    id: u16,
    data: &'a [u8],
}

impl<'a> Record<'a> {
    /// Every record of a stream.
    /// # Errors
    /// When one is cut short, or there are too many.
    pub fn all(stream: &'a [u8]) -> Result<Vec<Self>, String> {
        let mut out = Vec::new();
        let mut pos = 0usize;
        while pos + 4 <= stream.len() {
            let id = Le::new(stream).u16(pos)?;
            let len = Le::new(stream).u16(pos + 2)? as usize;
            let start = pos + 4;
            let data = stream
                .get(start..start + len)
                .ok_or_else(|| "truncated BIFF record".to_string())?;
            pos = start + len;
            out.push(Self { id, data });
            if out.len() > 200_000 {
                return Err("too many BIFF records".to_string());
            }
        }
        Ok(out)
    }
}

/// A string as BIFF8 stores it, in one or two bytes a character.
pub struct BiffText;

impl BiffText {
    /// The string at `at`, and how many bytes it takes there.
    /// # Errors
    /// When the data ends before the string does.
    pub fn read(data: &[u8], at: usize) -> Result<(String, usize), String> {
        let count = Le::new(data).u16(at)? as usize;
        let flags = *data
            .get(at + 2)
            .ok_or_else(|| "truncated BIFF string".to_string())?;
        let (text, used) = if flags & 1 == 1 {
            let bytes = data
                .get(at + 3..at + 3 + count * 2)
                .ok_or_else(|| "truncated BIFF string".to_string())?;
            (Self::utf16(bytes), count * 2)
        } else {
            let bytes = data
                .get(at + 3..at + 3 + count)
                .ok_or_else(|| "truncated BIFF string".to_string())?;
            (bytes.iter().map(|byte| *byte as char).collect(), count)
        };
        let mut end = at + 3 + used;
        if flags & 0x08 != 0 {
            let runs = Le::new(data).u16(end)? as usize;
            end += 2 + runs * 4;
        }
        if flags & 0x04 != 0 {
            end += 4;
        }
        Ok((text, end.saturating_sub(at)))
    }

    /// Little-endian UTF-16 as text, a broken pair replaced.
    #[must_use]
    pub fn utf16(bytes: &[u8]) -> String {
        String::from_utf16_lossy(
            &bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|unit| u16::from_le_bytes(*unit))
                .collect::<Vec<_>>(),
        )
    }
}

/// An RK number: 30 bits of an integer or a float, maybe in hundredths.
pub struct Rk;

impl Rk {
    #[must_use]
    pub fn value(packed: u32) -> Value {
        let scaled = packed & 2 != 0;
        let integer = packed & 1 != 0;
        let number = if integer {
            f64::from(i32::try_from(packed >> 2).unwrap_or(0))
        } else {
            f64::from_bits(u64::from(packed & 0xFFFF_FFFC) << 32)
        };
        Value::from(if scaled { number / 100.0 } else { number })
    }
}

#[cfg(test)]
mod tests;
