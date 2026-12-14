//! Parsing a stream, whole or as it arrives.

use super::*;
use crate::error::{Error, Result};
use alloc::vec::Vec;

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
    pub(crate) buf: Vec<u8>,
    pub(crate) pos: usize,
    pub(crate) eof: bool,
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
