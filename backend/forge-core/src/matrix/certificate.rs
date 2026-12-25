//! The public key inside a certificate, which is what this box remembers of
//! a server whose certificate nothing vouches for.

/// An X.509 certificate, as DER.
pub struct Certificate;

impl Certificate {
    /// One DER element at the start of `der`: (tag, contents, the whole
    /// element's length).
    fn element(der: &[u8]) -> Option<(u8, &[u8], usize)> {
        let tag = *der.first()?;
        let first = *der.get(1)? as usize;
        let (len, head) = if first < 0x80 {
            (first, 2)
        } else {
            let digits = first & 0x7f;
            if digits == 0 || digits > 4 {
                return None;
            }
            let mut len = 0usize;
            for i in 0..digits {
                len = (len << 8) | *der.get(2 + i)? as usize;
            }
            (len, 2 + digits)
        };
        let end = head.checked_add(len)?;
        Some((tag, der.get(head..end)?, end))
    }

    /// The `SubjectPublicKeyInfo`, as DER: the seventh element of the
    /// to-be-signed part, or the sixth when it has no version.
    #[must_use]
    pub fn public_key_info(cert: &[u8]) -> Option<&[u8]> {
        let (_, certificate, _) = Self::element(cert)?;
        let (_, tbs, _) = Self::element(certificate)?;
        let mut rest = tbs;
        let mut index = 0;
        loop {
            let (tag, _, len) = Self::element(rest)?;
            // [0] version is optional: skip it without counting.
            let counted = tag != 0xa0;
            if counted {
                if index == 5 {
                    return Some(&rest[..len]);
                }
                index += 1;
            }
            rest = &rest[len..];
        }
    }
}

#[cfg(test)]
mod tests;
