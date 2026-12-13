//! `InlineVec`: a hand-rolled, allocation-free vector for the few
//! places in this crate where capacity is genuinely bounded.
//!
//! Why hand-rolled instead of `heapless`/`arrayvec`: this crate is
//! `no_std` + alloc with `unsafe_code = "forbid"` and otherwise
//! dependency-free except BLAKE3. A fixed-capacity inline buffer
//! for `Copy + Default` elements needs no unsafe and no dependency:
//! storage is a plain `[T; N]` array plus a length, and the slice
//! view is just `&buf[..len]`.
//!
//! Why the `Copy + Default` bound: without `unsafe` there is no
//! sound way to hand out `&[T]` over `[Option<T>; N]` slots (and
//! `MaybeUninit` transmutes are exactly what the crate forbids).
//! That bound fits the bounded buffers this crate actually has —
//! chunk bytes (`u8`, capped at `MAX_CHUNK`), ids, hex — and does
//! not pretend to fit unbounded lists (blob chunk lists, tree
//! entries), which stay `Vec` by necessity.
//!
//! Overflow is a value result, never a panic and never a silent
//! truncation: `push` hands the element back, `extend_from_slice`
//! is all-or-nothing.

use core::fmt;
use core::ops::{Deref, DerefMut, Index, IndexMut, Range, RangeFull};

use crate::error::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapacityError;

impl fmt::Display for CapacityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("inline vector capacity exceeded")
    }
}

impl core::error::Error for CapacityError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineVec<T: Copy + Default, const N: usize> {
    buf: [T; N],
    len: usize,
}

impl<T: Copy + Default, const N: usize> InlineVec<T, N> {
    pub fn new() -> Self {
        Self {
            buf: [T::default(); N],
            len: 0,
        }
    }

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
    pub fn extend_from_slice(&mut self, items: &[T]) -> Result<(), CapacityError> {
        if items.len() > N - self.len {
            return Err(CapacityError);
        }
        let start = self.len;
        self.buf[start..start + items.len()].copy_from_slice(items);
        self.len += items.len();
        Ok(())
    }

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

impl<T: Copy + Default, const N: usize> Deref for InlineVec<T, N> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}

impl<T: Copy + Default, const N: usize> DerefMut for InlineVec<T, N> {
    fn deref_mut(&mut self) -> &mut [T] {
        self.as_mut_slice()
    }
}

impl<T: Copy + Default, const N: usize> Index<usize> for InlineVec<T, N> {
    type Output = T;

    fn index(&self, index: usize) -> &T {
        &self.buf[index]
    }
}

impl<T: Copy + Default, const N: usize> IndexMut<usize> for InlineVec<T, N> {
    fn index_mut(&mut self, index: usize) -> &mut T {
        &mut self.buf[index]
    }
}

impl<T: Copy + Default, const N: usize> Index<RangeFull> for InlineVec<T, N> {
    type Output = [T];

    fn index(&self, _index: RangeFull) -> &[T] {
        self.as_slice()
    }
}

impl<T: Copy + Default, const N: usize> Index<Range<usize>> for InlineVec<T, N> {
    type Output = [T];

    fn index(&self, index: Range<usize>) -> &[T] {
        &self.as_slice()[index]
    }
}

impl<T: Copy + Default, const N: usize> IndexMut<RangeFull> for InlineVec<T, N> {
    fn index_mut(&mut self, _index: RangeFull) -> &mut [T] {
        self.as_mut_slice()
    }
}

impl<T: Copy + Default, const N: usize> IndexMut<Range<usize>> for InlineVec<T, N> {
    fn index_mut(&mut self, index: Range<usize>) -> &mut [T] {
        &mut self.as_mut_slice()[index]
    }
}

impl<T: Copy + Default, const N: usize> IntoIterator for InlineVec<T, N> {
    type Item = T;
    type IntoIter = InlineVecIntoIter<T, N>;

    fn into_iter(self) -> Self::IntoIter {
        InlineVecIntoIter {
            buf: self.buf,
            front: 0,
            back: self.len,
        }
    }
}

pub struct InlineVecIntoIter<T: Copy + Default, const N: usize> {
    buf: [T; N],
    front: usize,
    back: usize,
}

impl<T: Copy + Default, const N: usize> Iterator for InlineVecIntoIter<T, N> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        if self.front >= self.back {
            return None;
        }
        let v = self.buf[self.front];
        self.front += 1;
        Some(v)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.back - self.front;
        (remaining, Some(remaining))
    }
}

impl<T: Copy + Default, const N: usize> DoubleEndedIterator for InlineVecIntoIter<T, N> {
    fn next_back(&mut self) -> Option<T> {
        if self.front >= self.back {
            return None;
        }
        self.back -= 1;
        Some(self.buf[self.back])
    }
}

impl<T: Copy + Default, const N: usize> ExactSizeIterator for InlineVecIntoIter<T, N> {}

/// Map an `InlineVec` overflow into the crate error type (for the
/// call sites whose capacity is an invariant, so overflow means a
/// corrupt constant relationship, not user data).
impl From<CapacityError> for Error {
    fn from(_: CapacityError) -> Error {
        Error::Corrupt("inline vector capacity exceeded")
    }
}
