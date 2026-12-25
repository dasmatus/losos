//! How far ffmpeg is behind the page.

use core::sync::atomic::{AtomicUsize, Ordering};

use super::Limits;

/// Bytes the page sent that ffmpeg has not taken yet. The socket's reader
/// adds to it and ffmpeg's writer takes away.
#[derive(Debug, Default)]
pub struct Backlog(AtomicUsize);

impl Backlog {
    /// A chunk of `len` bytes came. False when that puts ffmpeg too far
    /// behind and the stream is given up.
    pub fn take(&self, len: usize) -> bool {
        self.0.fetch_add(len, Ordering::Relaxed) + len <= Limits::backlog()
    }

    /// ffmpeg took a chunk of `len` bytes.
    pub fn wrote(&self, len: usize) {
        self.0.fetch_sub(len, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stream_is_given_up_only_past_the_limit() {
        let backlog = Backlog::default();
        assert!(backlog.take(Limits::backlog()));
        assert!(!backlog.take(1));
    }

    #[test]
    fn what_ffmpeg_took_makes_room_again() {
        let backlog = Backlog::default();
        assert!(backlog.take(Limits::backlog()));
        backlog.wrote(Limits::chunk());
        assert!(backlog.take(Limits::chunk()));
        assert!(!backlog.take(1));
    }
}
