//! Reading and writing big-endian TPM bytes.

use alloc::vec::Vec;

use super::TpmError;

/// A cursor over big-endian TPM bytes.
pub(super) struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    pub(super) fn new(bytes: &'a [u8]) -> Self {
        Reader { bytes, at: 0 }
    }

    pub(super) fn take(&mut self, n: usize) -> Result<&'a [u8], TpmError> {
        let end = self
            .at
            .checked_add(n)
            .filter(|end| *end <= self.bytes.len())
            .ok_or(TpmError::Malformed("truncated"))?;
        let out = &self.bytes[self.at..end];
        self.at = end;
        Ok(out)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], TpmError> {
        let mut out = [0u8; N];
        out.copy_from_slice(self.take(N)?);
        Ok(out)
    }

    pub(super) fn u8(&mut self) -> Result<u8, TpmError> {
        self.array().map(u8::from_be_bytes)
    }

    pub(super) fn u16(&mut self) -> Result<u16, TpmError> {
        self.array().map(u16::from_be_bytes)
    }

    pub(super) fn u32(&mut self) -> Result<u32, TpmError> {
        self.array().map(u32::from_be_bytes)
    }

    pub(super) fn u64(&mut self) -> Result<u64, TpmError> {
        self.array().map(u64::from_be_bytes)
    }

    /// A `TPM2B_*`: a u16 size, then that many bytes.
    pub(super) fn sized(&mut self) -> Result<&'a [u8], TpmError> {
        let size = self.u16()?;
        self.take(usize::from(size))
    }

    pub(super) fn done(&self) -> Result<(), TpmError> {
        if self.at == self.bytes.len() {
            Ok(())
        } else {
            Err(TpmError::Malformed("trailing bytes"))
        }
    }
}

/// Bytes to be written as a `TPM2B_*`.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub(super) struct Sized2b<'a>(&'a [u8]);

impl Sized2b<'_> {
    pub(super) fn to_vec(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.0.len() + 2);
        let size = u16::try_from(self.0.len()).unwrap_or(u16::MAX);
        out.extend_from_slice(&size.to_be_bytes());
        out.extend_from_slice(self.0);
        out
    }
}
