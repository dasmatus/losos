//! The vector itself, its capacity error and its own methods.

use crate::error::Error;
use core::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapacityError;

impl fmt::Display for CapacityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("inline vector capacity exceeded")
    }
}

impl core::error::Error for CapacityError {}

#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(buf), edit(buf), take(buf))]
pub struct InlineVec<T: Copy + Default, const N: usize> {
    buf: [T; N],
    len: usize,
}

impl<T: Copy + Default, const N: usize> InlineVec<T, N> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            buf: [T::default(); N],
            len: 0,
        }
    }

    #[must_use]
    pub const fn capacity() -> usize {
        N
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Append `value`, or hand it back when full.
    /// # Errors
    /// Hands the value back when the vector is full.
    pub fn push(&mut self, value: T) -> Result<(), T> {
        if self.len == N {
            return Err(value);
        }
        self.buf[self.len] = value;
        self.len += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        Some(self.buf[self.len])
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }

    pub fn as_slice(&self) -> &[T] {
        &self.buf[..self.len]
    }

    pub fn as_mut_slice(&mut self) -> &mut [T] {
        &mut self.buf[..self.len]
    }

    /// Append a whole slice, or nothing at all when it would not
    /// fit (no partial appends to reason about).
    /// # Errors
    /// Fails when the items do not fit the inline capacity.
    pub fn extend_from_slice(&mut self, items: &[T]) -> Result<(), CapacityError> {
        if items.len() > N - self.len {
            return Err(CapacityError);
        }
        let start = self.len;
        self.buf[start..start + items.len()].copy_from_slice(items);
        self.len += items.len();
        Ok(())
    }

    /// A vector holding copies of the items.
    /// # Errors
    /// Fails when the items do not fit the inline capacity.
    pub fn from_slice(items: &[T]) -> Result<Self, CapacityError> {
        let mut v = Self::new();
        v.extend_from_slice(items)?;
        Ok(v)
    }
}

impl<T: Copy + Default, const N: usize> Default for InlineVec<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

/// Map an `InlineVec` overflow into the crate error type (for the
/// call sites whose capacity is an invariant, so overflow means a
/// corrupt constant relationship, not user data).
impl From<CapacityError> for Error {
    fn from(_: CapacityError) -> Error {
        Error::Corrupt("inline vector capacity exceeded")
    }
}
