//! Reading a job's log back, a piece at a time.

use super::Ci;
use std::io::{Read, Seek, SeekFrom};

/// How much of a log one answer holds.
enum Piece {
    /// Six times this, which is what control bytes become as JSON, still
    /// fits in the 8 MiB a field's answer may have.
    Bytes = 1 << 20,
}

impl Ci {
    /// A job's log from byte `from`: a piece of it, and the reader asks on
    /// from where it ends until nothing comes.
    pub fn read_log(&self, job: i64, from: u64) -> String {
        let Ok(mut file) = std::fs::File::open(self.log_path(job)) else {
            return String::new();
        };
        let _ = file.seek(SeekFrom::Start(from));
        let mut piece = Vec::new();
        let _ = file.take(Piece::Bytes as u64).read_to_end(&mut piece);
        if piece.len() == Piece::Bytes as usize {
            // The last letter may go on in the next piece: leave it to that.
            let tail = piece.len() - 4;
            let begins = piece[tail..].iter().rposition(|byte| byte & 0xC0 != 0x80);
            piece.truncate(tail + begins.unwrap_or(4));
        }
        String::from_utf8_lossy(&piece).into_owned()
    }
}
