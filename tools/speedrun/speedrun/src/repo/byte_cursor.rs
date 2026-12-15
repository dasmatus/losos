//! Reading a byte slice front to back.

/// Reading a byte slice front to back, each read moving past what it took.
pub(crate) trait ByteCursor<'a> {
    fn take_bytes(&mut self, n: usize) -> Option<&'a [u8]>;
    fn take_array<const N: usize>(&mut self) -> Option<[u8; N]>;
}

impl<'a> ByteCursor<'a> for &'a [u8] {
    fn take_bytes(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, rest) = (self.get(..n)?, self.get(n..)?);
        *self = rest;
        Some(head)
    }

    fn take_array<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.take_bytes(N)?.try_into().ok()
    }
}
