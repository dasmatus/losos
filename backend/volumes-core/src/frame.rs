//! The frames between this box's volume service and its hivemind: a
//! length, then the bytes. An answer's first byte says whether it is one.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use anyhow::{bail, ensure};

use crate::message::{Message, Reply};

/// The longest frame either side takes, in bytes.
#[derive(Debug, Clone, Copy)]
#[repr(u32)]
enum Limit {
    Frame = 32 * 1024 * 1024,
}

/// One length-prefixed frame.
pub struct Frame;

impl Frame {
    /// The length to send before `frame`.
    ///
    /// # Errors
    /// The frame is too long.
    pub fn length(frame: &[u8]) -> anyhow::Result<[u8; 4]> {
        let len = u32::try_from(frame.len())?;
        ensure!(len <= Limit::Frame as u32, "a frame too long");
        Ok(len.to_le_bytes())
    }

    /// How many bytes follow the length `len`.
    ///
    /// # Errors
    /// The frame is too long.
    pub fn follows(len: [u8; 4]) -> anyhow::Result<usize> {
        let len = u32::from_le_bytes(len);
        ensure!(len <= Limit::Frame as u32, "a frame too long");
        Ok(usize::try_from(len)?)
    }

    /// An answer frame: whether it is one, then its bytes or the reason.
    #[must_use]
    pub fn answer(answer: anyhow::Result<Vec<u8>>) -> Vec<u8> {
        let (first, mut rest) = match answer {
            Ok(bytes) => (1, bytes),
            Err(error) => (0, format!("{error:#}").into_bytes()),
        };
        rest.insert(0, first);
        rest
    }

    /// The reply in an answer frame.
    ///
    /// # Errors
    /// It carries a reason instead, or nothing readable.
    pub fn read_answer(answer: &[u8]) -> anyhow::Result<Message<Reply>> {
        match answer.split_first() {
            Some((1, bytes)) => Message::decode(bytes),
            Some((_, why)) => bail!("{}", String::from_utf8_lossy(why)),
            None => bail!("an empty answer"),
        }
    }
}

#[cfg(test)]
mod tests;
