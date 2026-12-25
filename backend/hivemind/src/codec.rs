//! The byte format of objects and heads: little-endian integers and
//! length-prefixed byte strings, nothing self-describing, so an object
//! is as small as it can be and has exactly one encoding.

use alloc::vec::Vec;

use crate::clock::VersionVector;
use crate::error::Error;
use crate::id::ObjectId;

/// Appends values to a buffer.
#[derive(Debug, Default, losos_fields::Fields)]
#[fields(names(value), get, edit, take)]
pub struct Writer(Vec<u8>);

impl Writer {
    pub fn byte(&mut self, b: u8) {
        self.0.push(b);
    }

    pub fn number(&mut self, n: u64) {
        self.0.extend_from_slice(&n.to_le_bytes());
    }

    pub fn bytes(&mut self, b: &[u8]) {
        self.number(b.len() as u64);
        self.0.extend_from_slice(b);
    }

    pub fn id(&mut self, id: &ObjectId) {
        self.0.extend_from_slice(&id.bytes());
    }

    pub fn clock(&mut self, vv: &VersionVector) {
        self.number(vv.value().len() as u64);
        for (writer, n) in vv.value() {
            self.number(*writer);
            self.number(*n);
        }
    }
}

/// Reads values back, refusing anything short or trailing.
#[derive(Debug, losos_fields::Fields)]
#[fields(names(value), get, edit, new)]
pub struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    /// # Errors
    /// [`Error::Malformed`] when the input ends early.
    pub fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        if self.0.len() < n {
            return Err(Error::Malformed);
        }
        let (head, rest) = self.0.split_at(n);
        self.0 = rest;
        Ok(head)
    }

    /// # Errors
    /// [`Error::Malformed`] when the input ends early.
    pub fn byte(&mut self) -> Result<u8, Error> {
        Ok(self.take(1)?[0])
    }

    /// # Errors
    /// [`Error::Malformed`] when the input ends early.
    pub fn number(&mut self) -> Result<u64, Error> {
        let raw = self.take(8)?;
        let mut le = [0u8; 8];
        le.copy_from_slice(raw);
        Ok(u64::from_le_bytes(le))
    }

    /// # Errors
    /// [`Error::Malformed`] when the length is past the input.
    pub fn bytes(&mut self) -> Result<&'a [u8], Error> {
        let n = usize::try_from(self.number()?).map_err(|_| Error::Malformed)?;
        self.take(n)
    }

    /// # Errors
    /// [`Error::Malformed`] when the input ends early.
    pub fn id(&mut self) -> Result<ObjectId, Error> {
        let mut id = [0u8; 32];
        id.copy_from_slice(self.take(32)?);
        Ok(ObjectId::new(id))
    }

    /// # Errors
    /// [`Error::Malformed`] when the input ends early.
    pub fn clock(&mut self) -> Result<VersionVector, Error> {
        let mut vv = VersionVector::default();
        for _ in 0..self.number()? {
            let writer = self.number()?;
            vv.value_mut().insert(writer, self.number()?);
        }
        Ok(vv)
    }

    /// # Errors
    /// [`Error::Malformed`] when bytes are left over.
    pub fn end(&self) -> Result<(), Error> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(Error::Malformed)
        }
    }
}
