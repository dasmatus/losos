//! The JSON lines a stdio MCP server writes, each and all of them bounded
//! before they are held: a server may write forever and never end a line.

use super::McpLimit;
use serde_json::Value;
use std::io::{BufRead, Read};

/// The values on `reader`, one a line, until it ends or a bound is passed.
/// A line that is not JSON is skipped.
pub(super) struct JsonLines<R> {
    reader: R,
    left: usize,
}

impl<R: BufRead> JsonLines<R> {
    pub(super) fn of(reader: R) -> Self {
        JsonLines {
            reader,
            left: McpLimit::ResponseBytes.count(),
        }
    }

    /// The next line's bytes, or `None` at the end or past a bound.
    fn line(&mut self) -> Option<Vec<u8>> {
        let most = self.left.min(McpLimit::LineBytes.count());
        let room = u64::try_from(most).ok()?.saturating_add(1);
        let mut line = Vec::new();
        let read = self
            .reader
            .by_ref()
            .take(room)
            .read_until(b'\n', &mut line)
            .ok()?;
        if read == 0 || read > most {
            return None;
        }
        self.left -= read;
        Some(line)
    }
}

impl<R: BufRead> Iterator for JsonLines<R> {
    type Item = Value;

    fn next(&mut self) -> Option<Value> {
        loop {
            if let Ok(value) = serde_json::from_slice(&self.line()?) {
                return Some(value);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufReader;

    /// A server that writes `x` forever, counting what was taken of it.
    struct Endless(usize);

    impl Read for Endless {
        fn read(&mut self, room: &mut [u8]) -> std::io::Result<usize> {
            room.fill(b'x');
            self.0 += room.len();
            Ok(room.len())
        }
    }

    #[test]
    fn a_line_that_never_ends_is_dropped_at_the_bound() {
        let mut server = Endless(0);
        assert_eq!(JsonLines::of(BufReader::new(&mut server)).next(), None);
        assert!(
            server.0 <= McpLimit::LineBytes.count() + 16 * 1024,
            "{}",
            server.0
        );
    }

    #[test]
    fn all_lines_together_are_bounded() {
        let line = format!("{}\n", "1".repeat(9));
        let written = line.repeat(McpLimit::ResponseBytes.count() / line.len() + 50);
        let read = JsonLines::of(written.as_bytes()).count();
        assert_eq!(read, McpLimit::ResponseBytes.count() / line.len());
    }

    #[test]
    fn values_come_one_a_line_and_noise_is_skipped() {
        let written = b"{\"id\":1}\nstarting up\n\n{\"id\":2}";
        let ids: Vec<Value> = JsonLines::of(&written[..])
            .map(|value| value["id"].clone())
            .collect();
        assert_eq!(ids, [1, 2]);
    }
}
