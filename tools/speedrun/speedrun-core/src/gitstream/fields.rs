//! The fields inside a command: file changes, identities, object
//! names, marks and data blocks.

use super::{Cursor, GitChange, Hex, Ident, Mode, PathQuoting};
use crate::error::{Error, Result};
use alloc::{
    string::{String, ToString},
    vec::Vec,
};

pub(crate) trait StreamFields {
    fn parse_modify(&self, cur: &mut Cursor) -> Result<GitChange>;

    fn parse_ident(&self) -> Result<Ident>;

    fn parse_sha1(&self) -> Result<[u8; 20]>;

    fn parse_mark(&self) -> Result<u64>;

    fn parse_data_line(&self, cur: &mut Cursor) -> Result<Option<Vec<u8>>>;
}

impl StreamFields for str {
    fn parse_modify(&self, cur: &mut Cursor) -> Result<GitChange> {
        // `M <mode> <dataref> <path>`; path runs to end of line (it may
        // itself contain spaces when unquoted).
        let mut parts = self.splitn(3, ' ');
        let mode_s = parts.next().ok_or(Error::Corrupt("bad M line"))?;
        let dataref = parts.next().ok_or(Error::Corrupt("bad M line"))?;
        let path = parts.next().ok_or(Error::Corrupt("bad M line"))?;
        let bits = u32::from_str_radix(mode_s.trim(), 8)
            .map_err(|_| Error::Corrupt("bad mode in M line"))?;
        let mode = Mode::from_bits(bits)?;
        let dataref = dataref.trim();
        if dataref == "inline" {
            let line = cur.need_line("truncated inline data")?;
            let text = String::from_utf8_lossy(line);
            let data = cur.read_data(text.trim_end())?;
            return Ok(GitChange::Inline {
                mode,
                path: path.trim().unquote_path(),
                data,
            });
        }
        if mode == Mode::Gitlink {
            return Ok(GitChange::Gitlink {
                sha: dataref.parse_sha1()?,
                path: path.trim().unquote_path(),
            });
        }
        let blob_mark = dataref.parse_mark()?;
        Ok(GitChange::Modify {
            mode,
            blob_mark,
            path: path.trim().unquote_path(),
        })
    }

    fn parse_ident(&self) -> Result<Ident> {
        // `Name <email> 1700000000 +0000`
        let mut rest = self;
        let mut time = 0i64;
        for _ in 0..2 {
            let Some(sp) = rest.rfind(' ') else {
                return Err(Error::Corrupt("bad author line"));
            };
            let tail = &rest[sp + 1..];
            if let Ok(n) = tail.parse::<i64>() {
                time = n;
            }
            rest = &rest[..sp];
        }
        Ok(Ident {
            name_email: rest.trim().to_string(),
            time,
        })
    }

    fn parse_sha1(&self) -> Result<[u8; 20]> {
        if self.len() != 40 {
            return Err(Error::Corrupt("bad gitlink sha1"));
        }
        let mut sha = [0u8; 20];
        let raw = self.as_bytes();
        for i in 0..20 {
            let hi = raw[2 * i]
                .hex_value()
                .map_err(|_| Error::Corrupt("bad hex in gitlink sha1"))?;
            let lo = raw[2 * i + 1]
                .hex_value()
                .map_err(|_| Error::Corrupt("bad hex in gitlink sha1"))?;
            sha[i] = (hi << 4) | lo;
        }
        Ok(sha)
    }

    fn parse_mark(&self) -> Result<u64> {
        // Same accepts as `u64::from_str` after the optional ':' (an
        // optional leading '+', then digits), without the str machinery.
        let err = || Error::Corrupt("bad mark (inline data is not imported)");
        let mut bytes = self.as_bytes();
        if bytes.first() == Some(&b':') {
            bytes = &bytes[1..];
        }
        if bytes.first() == Some(&b'+') {
            bytes = &bytes[1..];
        }
        if bytes.is_empty() {
            return Err(err());
        }
        let mut v: u64 = 0;
        for &b in bytes {
            if !b.is_ascii_digit() {
                return Err(err());
            }
            v = v
                .checked_mul(10)
                .and_then(|v| v.checked_add(u64::from(b - b'0')))
                .ok_or_else(err)?;
        }
        Ok(v)
    }

    fn parse_data_line(&self, cur: &mut Cursor) -> Result<Option<Vec<u8>>> {
        if self.starts_with("data ") {
            Ok(Some(cur.read_data(self)?))
        } else {
            Ok(None)
        }
    }
}

impl Cursor<'_> {
    pub(crate) fn read_data(&mut self, head: &str) -> Result<Vec<u8>> {
        let spec = head
            .strip_prefix("data ")
            .ok_or(Error::Corrupt("expected data"))?
            .trim();
        if let Ok(n) = spec.parse::<usize>() {
            let data = self
                .take(n)
                .ok_or_else(|| self.err("truncated data block"))?;
            // fast-export terminates counted data with a single LF that
            // is not part of the payload.
            if self.peek_byte() == Some(b'\n') {
                self.pos += 1;
            }
            Ok(data)
        } else if let Some(delim) = spec.strip_prefix("<<") {
            let delim = delim.trim();
            let mut out = Vec::new();
            loop {
                let line = self.need_line("unterminated data block")?;
                if line == delim.as_bytes() {
                    break;
                }
                out.extend_from_slice(line);
                out.push(b'\n');
            }
            Ok(out)
        } else {
            Err(Error::Corrupt("bad data line"))
        }
    }
}
