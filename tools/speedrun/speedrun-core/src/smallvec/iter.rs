//! Owning iteration.

use super::InlineVec;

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
    pub(crate) buf: [T; N],
    pub(crate) front: usize,
    pub(crate) back: usize,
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
