//! Numbers and byte strings in a frame's body, big endian.

use alloc::vec::Vec;

use crate::Broken;

/// A body being written.
#[derive(Default)]
pub(crate) struct Pack(Vec<u8>);

impl Pack {
    pub(crate) fn byte(mut self, value: u8) -> Self {
        self.0.push(value);
        self
    }

    pub(crate) fn short(mut self, value: u16) -> Self {
        self.0.extend_from_slice(&value.to_be_bytes());
        self
    }

    pub(crate) fn number(mut self, value: u32) -> Self {
        self.0.extend_from_slice(&value.to_be_bytes());
        self
    }

    pub(crate) fn long(mut self, value: u64) -> Self {
        self.0.extend_from_slice(&value.to_be_bytes());
        self
    }

    /// Bytes with their length ahead of them. A length over 32 bits makes a
    /// body far over the frame's limit, which refuses it.
    pub(crate) fn text(self, value: &[u8]) -> Self {
        let length = u32::try_from(value.len()).unwrap_or(u32::MAX);
        self.number(length).rest(value)
    }

    /// Bytes to the end of the body.
    pub(crate) fn rest(mut self, value: &[u8]) -> Self {
        self.0.extend_from_slice(value);
        self
    }

    pub(crate) fn body(self) -> Vec<u8> {
        self.0
    }
}

/// A body being read.
pub(crate) struct Unpack<'body>(&'body [u8]);

impl<'body> Unpack<'body> {
    pub(crate) fn new(body: &'body [u8]) -> Self {
        Self(body)
    }

    fn take(&mut self, length: usize) -> Result<&'body [u8], Broken> {
        let (taken, rest) = self.0.split_at_checked(length).ok_or(Broken::Unreadable)?;
        self.0 = rest;
        Ok(taken)
    }

    pub(crate) fn array<const LENGTH: usize>(&mut self) -> Result<[u8; LENGTH], Broken> {
        self.take(LENGTH)?
            .try_into()
            .map_err(|_| Broken::Unreadable)
    }

    pub(crate) fn byte(&mut self) -> Result<u8, Broken> {
        Ok(self.array::<1>()?[0])
    }

    pub(crate) fn short(&mut self) -> Result<u16, Broken> {
        Ok(u16::from_be_bytes(self.array()?))
    }

    pub(crate) fn number(&mut self) -> Result<u32, Broken> {
        Ok(u32::from_be_bytes(self.array()?))
    }

    pub(crate) fn long(&mut self) -> Result<u64, Broken> {
        Ok(u64::from_be_bytes(self.array()?))
    }

    pub(crate) fn text(&mut self) -> Result<Vec<u8>, Broken> {
        let length = usize::try_from(self.number()?).map_err(|_| Broken::TooLong)?;
        Ok(self.take(length)?.to_vec())
    }

    pub(crate) fn rest(&mut self) -> Vec<u8> {
        core::mem::take(&mut self.0).to_vec()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Nothing may be left over.
    pub(crate) fn end(&self) -> Result<(), Broken> {
        if self.is_empty() {
            Ok(())
        } else {
            Err(Broken::Unreadable)
        }
    }
}
