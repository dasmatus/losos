//! A read position over an encoded object.

use crate::error::{Error, Result};
use crate::hash::ObjectId;
use alloc::string::{String, ToString};

#[derive(losos_fields::Fields)]
#[fields(get(pos), set(pos), new)]
pub(crate) struct Cursor<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    pub(crate) fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        if self.buf.len() - self.pos < n {
            return Err(Error::Corrupt("truncated object"));
        }
        let s = &self.buf[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }

    pub(crate) fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_be_bytes(
            self.take(4)?
                .try_into()
                .map_err(|_| Error::Corrupt("bad u32"))?,
        ))
    }

    pub(crate) fn take_id(&mut self) -> Result<ObjectId> {
        let mut raw = [0u8; 32];
        raw.copy_from_slice(self.take(32)?);
        Ok(ObjectId::new(raw))
    }

    pub(crate) fn string(&mut self) -> Result<String> {
        let n = self.u32()? as usize;
        let raw = self.take(n)?;
        let s = core::str::from_utf8(raw).map_err(|_| Error::Corrupt("invalid utf-8"))?;
        Ok(s.to_string())
    }

    /// An optional field that ends the object: its bytes, if any.
    pub(crate) fn rest_field(&mut self) -> Result<Option<alloc::vec::Vec<u8>>> {
        if self.pos == self.buf.len() {
            return Ok(None);
        }
        let n = self.u32()? as usize;
        Ok(Some(self.take(n)?.to_vec()))
    }
}
