//! A read position over the buffered stream.

use crate::error::{Error, Result};
use alloc::vec::Vec;

#[derive(losos_fields::Fields)]
#[fields(get(buf, pos, incomplete), set(pos), edit(buf, pos), build)]
pub(crate) struct Cursor<'a> {
    buf: &'a [u8],
    pos: usize,
    eof: bool,
    incomplete: bool,
}

pub(crate) trait FindNewline {
    /// Index of the first `\n` in `hay`, or `hay.len()`. Eight bytes at
    /// a time (SWAR): header lines are short, so the scalar tail is the
    /// common exit, but long non-ASCII path lines stop paying per-byte.
    fn find_newline(&self) -> usize;
}

impl FindNewline for [u8] {
    fn find_newline(&self) -> usize {
        let mut off = 0;
        for chunk in self.as_chunks::<8>().0 {
            let word = u64::from_le_bytes(*chunk) ^ (SwarMask::Newline as u64);
            let found = word.wrapping_sub(SwarMask::Low as u64) & !word & (SwarMask::High as u64);
            if found != 0 {
                return off + (found.trailing_zeros() / 8) as usize;
            }
            off += 8;
        }
        match self[off..].iter().position(|b| *b == b'\n') {
            Some(p) => off + p,
            None => self.len(),
        }
    }
}

impl<'a> Cursor<'a> {
    /// The next line as a slice of the input (no copy, no `\n`), or
    /// `None` at end of stream. The `'a` lifetime is what lets
    /// callers hold the line across further cursor movement.
    pub(crate) fn next_line(&mut self) -> Option<&'a [u8]> {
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
        let end = rest.find_newline();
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

    pub(crate) fn err(&self, msg: &'static str) -> Error {
        if self.incomplete {
            Error::Incomplete
        } else {
            Error::Corrupt(msg)
        }
    }

    pub(crate) fn need_line(&mut self, msg: &'static str) -> Result<&'a [u8]> {
        self.next_line().ok_or_else(|| self.err(msg))
    }

    pub(crate) fn peek_byte(&self) -> Option<u8> {
        self.buf.get(self.pos).copied()
    }

    pub(crate) fn take(&mut self, n: usize) -> Option<Vec<u8>> {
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

/// The masks of the eight-bytes-at-a-time newline search.
#[repr(u64)]
#[derive(Clone, Copy)]
enum SwarMask {
    Low = 0x0101_0101_0101_0101,
    High = 0x8080_8080_8080_8080,
    Newline = 0x0a0a_0a0a_0a0a_0a0a,
}
