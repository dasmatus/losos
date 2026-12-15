//! Parsing a stream, whole or as it arrives.

use super::{Cursor, ExportItem};
use crate::error::{Error, Result};
use alloc::vec::Vec;

pub trait ParseGitStream {
    /// Parse a whole fast-export stream.
    /// # Errors
    /// Fails on input that is not a git fast-export stream.
    fn parse_git_stream(&self) -> Result<Vec<ExportItem>>;
}

impl ParseGitStream for [u8] {
    fn parse_git_stream(&self) -> Result<Vec<ExportItem>> {
        let mut parser = StreamParser::new();
        parser.push_data(self);
        parser.finish();
        let mut out = Vec::new();
        while let Some(item) = parser.next_item()? {
            out.push(item);
        }
        Ok(out)
    }
}

/// Fast-export parsed as it streams: `push_data` bytes, `next_item` until it
/// says more input is needed (`Ok(None)`), `finish` at EOF. Memory is the
/// largest item plus the unparsed tail; an incomplete item is retried from
/// its start, and blob data is copied once, when all of it is there.
pub struct StreamParser {
    pub(crate) buf: Vec<u8>,
    pub(crate) pos: usize,
    pub(crate) eof: bool,
}

impl StreamParser {
    #[must_use]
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

    /// The next item of the stream, or `None` at its end.
    /// # Errors
    /// Fails on input that is not a git fast-export stream.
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
        match cur.parse_one() {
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
