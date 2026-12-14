//! A parser for the subset of `git fast-export` that backward
//! compatibility needs: blobs, commits with marks, parents, authors
//! and filemodify/delete lines, resets, and the progress/feature
//! noise around them. Pure bytes in, structured items out — the CLI
//! runs `git fast-export` and applies the items to the store, so the
//! format rules are tested here without git installed.
//!
//! Renames, copies and tags are rejected rather than misparsed:
//! importing them silently wrong would be worse than refusing.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

use crate::error::{Error, Result};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ident {
    pub name_email: String,
    pub time: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitChange {
    Modify {
        mode: u32,
        blob_mark: u64,
        path: String,
    },
    /// A submodule entry: the referenced commit's SHA-1, carried
    /// verbatim (it names a commit in another repository, so there
    /// is no blob payload in the stream to import).
    Gitlink {
        sha: [u8; 20],
        path: String,
    },
    /// `M <mode> inline <path>` + data block: content carried in
    /// the commit itself rather than as a marked blob.
    Inline {
        mode: u32,
        path: String,
        data: Vec<u8>,
    },
    Delete {
        path: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportItem {
    Blob {
        mark: u64,
        data: Vec<u8>,
    },
    Commit {
        reference: String,
        mark: Option<u64>,
        author: Option<Ident>,
        message: Vec<u8>,
        from: Option<u64>,
        merges: Vec<u64>,
        changes: Vec<GitChange>,
        delete_all: bool,
    },
    Reset {
        reference: String,
        from: Option<u64>,
    },
}

/// Parse a whole fast-export stream.
pub fn parse(input: &[u8]) -> Result<Vec<ExportItem>> {
    let mut parser = StreamParser::new();
    parser.push_data(input);
    parser.finish();
    let mut out = Vec::new();
    while let Some(item) = parser.next_item()? {
        out.push(item);
    }
    Ok(out)
}

/// Incremental fast-export parser for streamed input: feed bytes
/// as they arrive (`push_data`), pull items out (`next_item`
/// returns `Ok(None)` when more input is needed), call `finish`
/// at EOF. Memory is bounded by the largest single item plus the
/// buffered-but-unparsed tail — consumed bytes are compacted away
/// between items — instead of the whole stream plus a retained
/// copy of every blob. Incomplete items are retried from their
/// start once more data lands (headers re-scan; blob data is only
/// copied once, when its counted length is fully present).
pub struct StreamParser {
    buf: Vec<u8>,
    pos: usize,
    eof: bool,
}

impl StreamParser {
    pub fn new() -> Self {
        StreamParser {
            buf: Vec::new(),
            pos: 0,
            eof: false,
        }
    }

    pub fn push_data(&mut self, data: &[u8]) {
        if self.pos == self.buf.len() {
            self.buf.clear();
            self.pos = 0;
        } else if self.pos >= 1 << 20 {
            self.buf.drain(..self.pos);
            self.pos = 0;
        }
        self.buf.extend_from_slice(data);
    }

    pub fn finish(&mut self) {
        self.eof = true;
    }

    pub fn next_item(&mut self) -> Result<Option<ExportItem>> {
        if self.pos == self.buf.len() && self.pos > 0 {
            self.buf.clear();
            self.pos = 0;
        }
        let start = self.pos;
        let mut cur = Cursor {
            buf: &self.buf,
            pos: start,
            eof: self.eof,
            incomplete: false,
        };
        match parse_one(&mut cur) {
            Ok(item) => {
                self.pos = cur.pos;
                Ok(item)
            }
            Err(Error::Incomplete) => {
                self.pos = start;
                Ok(None)
            }
            Err(e) => Err(e),
        }
    }
}

impl Default for StreamParser {
    fn default() -> Self {
        Self::new()
    }
}

/// One top-level item, or `None` at a clean end of input. Blank
/// lines and progress/feature noise are consumed and skipped.
fn parse_one(cur: &mut Cursor) -> Result<Option<ExportItem>> {
    loop {
        let Some(line) = cur.next_line() else {
            if cur.incomplete {
                return Err(Error::Incomplete);
            }
            return Ok(None);
        };
        // Borrowed: Cow is the input slice itself when the line is
        // valid UTF-8, which header lines (almost) always are.
        let text = String::from_utf8_lossy(line);
        let head = text.trim_end();
        if head.is_empty() {
            continue;
        }
        if head == "blob" {
            return Ok(Some(parse_blob(cur)?));
        } else if let Some(reference) = head.strip_prefix("commit ") {
            return Ok(Some(parse_commit(cur, reference.trim().to_string())?));
        } else if let Some(reference) = head.strip_prefix("reset ") {
            return Ok(Some(parse_reset(cur, reference.trim().to_string())?));
        } else if head.starts_with("progress ")
            || head.starts_with("checkpoint")
            || head.starts_with("feature ")
            || head.starts_with("option ")
        {
            continue;
        } else if head.starts_with("tag ") {
            return Err(Error::Corrupt(
                "fast-export tags are not imported (export them with git)",
            ));
        } else {
            return Err(Error::Corrupt("unsupported fast-export command"));
        }
    }
}

fn parse_blob(cur: &mut Cursor) -> Result<ExportItem> {
    let mut mark = None;
    loop {
        let line = cur.need_line("truncated blob")?;
        let text = String::from_utf8_lossy(line);
        let head = text.trim_end();
        if let Some(m) = head.strip_prefix("mark ") {
            mark = Some(parse_mark(m.trim())?);
        } else if head.starts_with("original-oid ") {
            continue;
        } else if let Some(data) = parse_data_line(head, cur)? {
            return Ok(ExportItem::Blob {
                mark: mark.ok_or(Error::Corrupt("blob without mark"))?,
                data,
            });
        } else {
            return Err(Error::Corrupt("expected data in blob"));
        }
    }
}

fn parse_commit(cur: &mut Cursor, reference: String) -> Result<ExportItem> {
    let (mut mark, mut author, mut from) = (None, None, None);
    let mut merges = Vec::new();
    let message;
    loop {
        let line = cur.need_line("truncated commit")?;
        let text = String::from_utf8_lossy(line);
        let head = text.trim_end();
        if let Some(rest) = head.strip_prefix("data ") {
            let _ = rest;
            message = read_data(cur, head)?;
            break;
        } else if let Some(m) = head.strip_prefix("mark ") {
            mark = Some(parse_mark(m.trim())?);
        } else if let Some(a) = head.strip_prefix("author ") {
            author = Some(parse_ident(a.trim())?);
        } else if head.starts_with("committer ")
            || head.starts_with("encoding ")
            || head.starts_with("original-oid ")
        {
            continue;
        } else {
            return Err(Error::Corrupt("unexpected commit header line"));
        }
    }

    let mut changes = Vec::new();
    let mut delete_all = false;
    loop {
        // One scan per line: consume it, and rewind only when the
        // line turns out not to belong to this commit (blank or the
        // next top-level command), exactly as the old peek left it.
        let saved = cur.pos;
        let Some(line) = cur.next_line() else {
            if cur.incomplete {
                return Err(Error::Incomplete);
            }
            break;
        };
        let text = String::from_utf8_lossy(line);
        let head = text.trim_end();
        if head.is_empty() {
            cur.pos = saved;
            break;
        } else if head == "deleteall" {
            delete_all = true;
        } else if let Some(m) = head.strip_prefix("from ") {
            from = Some(parse_mark(m.trim())?);
        } else if let Some(m) = head.strip_prefix("merge ") {
            merges.push(parse_mark(m.trim())?);
        } else if let Some(rest) = head.strip_prefix("M ") {
            changes.push(parse_modify(rest, cur)?);
        } else if let Some(rest) = head.strip_prefix("D ") {
            changes.push(GitChange::Delete {
                path: unquote_path(rest.trim()),
            });
        } else if head.starts_with("R ") || head.starts_with("C ") {
            return Err(Error::Corrupt(
                "fast-export renames/copies are not imported",
            ));
        } else if is_top_level(head) {
            cur.pos = saved;
            break;
        } else {
            return Err(Error::Corrupt("unexpected file-change line"));
        }
    }
    Ok(ExportItem::Commit {
        reference,
        mark,
        author,
        message,
        from,
        merges,
        changes,
        delete_all,
    })
}

fn parse_reset(cur: &mut Cursor, reference: String) -> Result<ExportItem> {
    let mut from = None;
    while cur.pos < cur.buf.len() {
        let saved = cur.pos;
        let Some(line) = cur.next_line() else {
            if cur.incomplete {
                return Err(Error::Incomplete);
            }
            break;
        };
        let text = String::from_utf8_lossy(line);
        let head = text.trim_end();
        if let Some(m) = head.strip_prefix("from ") {
            from = Some(parse_mark(m.trim())?);
        } else {
            cur.pos = saved;
            break;
        }
    }
    Ok(ExportItem::Reset { reference, from })
}

fn is_top_level(head: &str) -> bool {
    head == "blob"
        || head.starts_with("commit ")
        || head.starts_with("reset ")
        || head.starts_with("progress ")
        || head.starts_with("checkpoint")
        || head.starts_with("feature ")
        || head.starts_with("tag ")
}

fn parse_modify(rest: &str, cur: &mut Cursor) -> Result<GitChange> {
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

fn parse_ident(text: &str) -> Result<Ident> {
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

fn parse_sha1(text: &str) -> Result<[u8; 20]> {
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

fn hex_val(b: u8) -> Result<u8> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => Err(Error::Corrupt("bad hex in gitlink sha1")),
    }
}

fn parse_mark(text: &str) -> Result<u64> {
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

fn parse_data_line(head: &str, cur: &mut Cursor) -> Result<Option<Vec<u8>>> {
    if head.starts_with("data ") {
        Ok(Some(read_data(cur, head)?))
    } else {
        Ok(None)
    }
}

fn read_data(cur: &mut Cursor, head: &str) -> Result<Vec<u8>> {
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

/// Undo fast-export's C-style path quoting (`"a\tb\303\251"`).
pub fn unquote_path(text: &str) -> String {
    let text = text.trim();
    let Some(inner) = text.strip_prefix('"').and_then(|t| t.strip_suffix('"')) else {
        return text.to_string();
    };
    let bytes = inner.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 1 < bytes.len() {
            match bytes[i + 1] {
                b'n' => out.push(b'\n'),
                b't' => out.push(b'\t'),
                b'"' => out.push(b'"'),
                b'\\' => out.push(b'\\'),
                c if (b'0'..=b'7').contains(&c) => {
                    let mut v = (c - b'0') as u32;
                    let mut used = 1;
                    while used < 3
                        && i + 1 + used < bytes.len()
                        && (b'0'..=b'7').contains(&bytes[i + 1 + used])
                    {
                        v = v * 8 + (bytes[i + 1 + used] - b'0') as u32;
                        used += 1;
                    }
                    out.push(v as u8);
                    i += 1 + used; // the backslash plus its digits
                    continue;
                }
                c => out.push(c),
            }
            i += 2;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    match String::from_utf8(out) {
        Ok(s) => s,
        Err(e) => String::from_utf8_lossy(e.as_bytes()).into_owned(),
    }
}

/// Quote a path for fast-import when it cannot ride raw.
pub fn quote_path(path: &str) -> String {
    let needs = path
        .bytes()
        .any(|b| b <= b' ' || b == b'"' || b == b'\\' || b >= 0x7f);
    if !needs {
        return path.to_string();
    }
    let mut out = String::from("\"");
    for &b in path.as_bytes() {
        match b {
            b'\n' => out.push_str("\\n"),
            b'\t' => out.push_str("\\t"),
            b'"' => out.push_str("\\\""),
            b'\\' => out.push_str("\\\\"),
            0x20..=0x7e => out.push(b as char),
            _ => out.push_str(&alloc::format!("\\{:03o}", b)),
        }
    }
    out.push('"');
    out
}

struct Cursor<'a> {
    buf: &'a [u8],
    pos: usize,
    eof: bool,
    incomplete: bool,
}

/// Index of the first `\n` in `hay`, or `hay.len()`. Eight bytes at
/// a time (SWAR): header lines are short, so the scalar tail is the
/// common exit, but long non-ASCII path lines stop paying per-byte.
fn find_newline(hay: &[u8]) -> usize {
    const LO: u64 = 0x0101_0101_0101_0101;
    const HI: u64 = 0x8080_8080_8080_8080;
    const NL: u64 = 0x0a0a_0a0a_0a0a_0a0a;
    let mut off = 0;
    for chunk in hay.as_chunks::<8>().0 {
        let word = u64::from_le_bytes(*chunk) ^ NL;
        let found = word.wrapping_sub(LO) & !word & HI;
        if found != 0 {
            return off + (found.trailing_zeros() / 8) as usize;
        }
        off += 8;
    }
    match hay[off..].iter().position(|b| *b == b'\n') {
        Some(p) => off + p,
        None => hay.len(),
    }
}

impl<'a> Cursor<'a> {
    /// The next line as a slice of the input (no copy, no `\n`), or
    /// `None` at end of stream. The `'a` lifetime is what lets
    /// callers hold the line across further cursor movement.
    fn next_line(&mut self) -> Option<&'a [u8]> {
        if self.pos >= self.buf.len() {
            // At the buffer end mid-stream is incomplete, not end
            // of input: more bytes may still arrive.
            if !self.eof {
                self.incomplete = true;
            }
            return None;
        }
        let start = self.pos;
        let rest = &self.buf[start..];
        let end = find_newline(rest);
        if end < rest.len() {
            self.pos = start + end + 1;
            Some(&rest[..end])
        } else if self.eof {
            self.pos = self.buf.len();
            Some(rest)
        } else {
            // No newline yet and more may come: not a line yet.
            // pos stays put so the retry rescans from the start.
            self.incomplete = true;
            None
        }
    }

    fn err(&self, msg: &'static str) -> Error {
        if self.incomplete {
            Error::Incomplete
        } else {
            Error::Corrupt(msg)
        }
    }

    fn need_line(&mut self, msg: &'static str) -> Result<&'a [u8]> {
        self.next_line().ok_or_else(|| self.err(msg))
    }

    fn peek_byte(&self) -> Option<u8> {
        self.buf.get(self.pos).copied()
    }

    fn take(&mut self, n: usize) -> Option<Vec<u8>> {
        if self.buf.len() - self.pos < n {
            if !self.eof {
                self.incomplete = true;
            }
            return None;
        }
        let s = self.buf[self.pos..self.pos + n].to_vec();
        self.pos += n;
        Some(s)
    }
}
