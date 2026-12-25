//! Slice access: deref and indexing.

use super::InlineVec;
use core::ops::{Deref, DerefMut, Index, IndexMut, Range, RangeFull};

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
        &self.buf()[index]
    }
}

impl<T: Copy + Default, const N: usize> IndexMut<usize> for InlineVec<T, N> {
    fn index_mut(&mut self, index: usize) -> &mut T {
        &mut self.buf_mut()[index]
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
