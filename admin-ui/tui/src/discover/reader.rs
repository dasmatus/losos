//! A bounds-checked reader of a DNS packet.

#[derive(losos_fields::Fields)]
#[fields(new)]
pub(crate) struct Reader<'a> {
    buf: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    /// Where the cursor is.
    pub(super) fn position(&self) -> usize {
        self.at
    }

    pub(super) fn u8(&mut self) -> Option<u8> {
        let b = *self.buf.get(self.at)?;
        self.at += 1;
        Some(b)
    }

    pub(crate) fn u16(&mut self) -> Option<u16> {
        Some(u16::from_be_bytes([self.u8()?, self.u8()?]))
    }

    pub(crate) fn bytes(&mut self, n: usize) -> Option<&[u8]> {
        let end = self.at.checked_add(n)?;
        let slice = self.buf.get(self.at..end)?;
        self.at = end;
        Some(slice)
    }

    /// A name at the cursor, compression pointers followed (16 at most).
    pub(crate) fn name(&mut self) -> Option<String> {
        let (name, next) = Self::name_at(self.buf, self.at)?;
        self.at = next;
        Some(name)
    }

    /// The name starting at `at`, lowercased and dotted, and where the bytes
    /// after it begin.
    pub(super) fn name_at(buf: &[u8], mut at: usize) -> Option<(String, usize)> {
        let mut labels: Vec<String> = Vec::new();
        let mut after = None;
        let mut jumps = 0;
        loop {
            let len = *buf.get(at)?;
            match len {
                0 => {
                    let next = after.unwrap_or(at + 1);
                    return Some((labels.join("."), next));
                }
                l if l & 0xC0 == 0xC0 => {
                    jumps += 1;
                    if jumps > 16 {
                        return None;
                    }
                    let low = *buf.get(at + 1)?;
                    if after.is_none() {
                        after = Some(at + 2);
                    }
                    at = (usize::from(l & 0x3F) << 8) | usize::from(low);
                }
                l if l & 0xC0 == 0 => {
                    let label = buf.get(at + 1..at + 1 + usize::from(l))?;
                    labels.push(String::from_utf8_lossy(label).to_ascii_lowercase());
                    if labels.len() > 128 {
                        return None;
                    }
                    at += 1 + usize::from(l);
                }
                _ => return None,
            }
        }
    }
}
