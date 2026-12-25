//! Docker's log answer: frames of the container's two streams.

use alloc::vec::Vec;

/// What a container wrote, its two streams apart.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Frames {
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

impl Frames {
    #[must_use]
    pub fn new(stdout: Vec<u8>, stderr: Vec<u8>) -> Self {
        Self { stdout, stderr }
    }

    /// Take the frames apart. Each has a head of eight bytes: the stream,
    /// three zeroes and the length, big end first. The first head that is not
    /// one ends the reading, and a frame cut short gives what it has.
    #[must_use]
    pub fn parse(mut answer: &[u8]) -> Self {
        let mut read = Self::default();
        while let Some((&[stream, 0, 0, 0, a, b, c, d], rest)) = answer.split_first_chunk() {
            let length = usize::try_from(u32::from_be_bytes([a, b, c, d])).unwrap_or(usize::MAX);
            let (said, after) = rest.split_at(length.min(rest.len()));
            match stream {
                0 => {}
                1 => read.stdout.extend_from_slice(said),
                2 => read.stderr.extend_from_slice(said),
                _ => break,
            }
            answer = after;
        }
        read
    }

    #[must_use]
    pub fn stdout(&self) -> &[u8] {
        &self.stdout
    }

    #[must_use]
    pub fn stderr(&self) -> &[u8] {
        &self.stderr
    }
}

#[cfg(test)]
#[path = "frames_tests.rs"]
mod tests;
