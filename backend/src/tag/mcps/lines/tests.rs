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
