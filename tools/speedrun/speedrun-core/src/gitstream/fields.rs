//! The fields inside a command: file changes, identities, object
//! names, marks and data blocks.

use super::*;
use crate::error::{Error, Result};
use alloc::{
    string::{String, ToString},
    vec::Vec,
};

pub(crate) fn parse_modify(rest: &str, cur: &mut Cursor) -> Result<GitChange> {
    // `M <mode> <dataref> <path>`; path runs to end of line (it may
    // itself contain spaces when unquoted).
    let mut parts = rest.splitn(3, ' ');
    let mode_s = parts.next().ok_or(Error::Corrupt("bad M line"))?;
    let dataref = parts.next().ok_or(Error::Corrupt("bad M line"))?;
    let path = parts.next().ok_or(Error::Corrupt("bad M line"))?;
    let mode =
        u32::from_str_radix(mode_s.trim(), 8).map_err(|_| Error::Corrupt("bad mode in M line"))?;
    let dataref = dataref.trim();
    if dataref == "inline" {
        let line = cur.need_line("truncated inline data")?;
        let text = String::from_utf8_lossy(line);
        let data = read_data(cur, text.trim_end())?;
        return Ok(GitChange::Inline {
            mode,
            path: unquote_path(path.trim()),
            data,
        });
    }
    if mode == crate::object::MODE_GITLINK {
        return Ok(GitChange::Gitlink {
            sha: parse_sha1(dataref)?,
            path: unquote_path(path.trim()),
        });
    }
    let blob_mark = parse_mark(dataref)?;
    Ok(GitChange::Modify {
        mode,
        blob_mark,
        path: unquote_path(path.trim()),
    })
}

pub(crate) fn parse_ident(text: &str) -> Result<Ident> {
    // `Name <email> 1700000000 +0000`
    let mut rest = text;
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

pub(crate) fn parse_sha1(text: &str) -> Result<[u8; 20]> {
    if text.len() != 40 {
        return Err(Error::Corrupt("bad gitlink sha1"));
    }
    let mut sha = [0u8; 20];
    let raw = text.as_bytes();
    for i in 0..20 {
        let hi = hex_val(raw[2 * i])?;
        let lo = hex_val(raw[2 * i + 1])?;
        sha[i] = (hi << 4) | lo;
    }
    Ok(sha)
}

pub(crate) fn hex_val(b: u8) -> Result<u8> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(Error::Corrupt("bad hex in gitlink sha1")),
    }
}

pub(crate) fn parse_mark(text: &str) -> Result<u64> {
    // Same accepts as `u64::from_str` after the optional ':' (an
    // optional leading '+', then digits), without the str machinery.
    let err = || Error::Corrupt("bad mark (inline data is not imported)");
    let mut bytes = text.as_bytes();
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

pub(crate) fn parse_data_line(head: &str, cur: &mut Cursor) -> Result<Option<Vec<u8>>> {
    if head.starts_with("data ") {
        Ok(Some(read_data(cur, head)?))
    } else {
        Ok(None)
    }
}

pub(crate) fn read_data(cur: &mut Cursor, head: &str) -> Result<Vec<u8>> {
    let spec = head
        .strip_prefix("data ")
        .ok_or(Error::Corrupt("expected data"))?
        .trim();
    if let Ok(n) = spec.parse::<usize>() {
        let data = cur.take(n).ok_or_else(|| cur.err("truncated data block"))?;
        // fast-export terminates counted data with a single LF that
        // is not part of the payload.
        if cur.peek_byte() == Some(b'\n') {
            cur.pos += 1;
        }
        Ok(data)
    } else if let Some(delim) = spec.strip_prefix("<<") {
        let delim = delim.trim();
        let mut out = Vec::new();
        loop {
            let line = cur.need_line("unterminated data block")?;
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
