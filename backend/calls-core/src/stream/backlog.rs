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
mod tests;
