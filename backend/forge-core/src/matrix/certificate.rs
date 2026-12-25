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
mod tests {
    use super::*;
    use alloc::vec;
    use alloc::vec::Vec;

    #[test]
    fn the_public_key_is_found_in_a_certificate() {
        // A minimal certificate shape: SEQ { SEQ tbs { [0] v, serial,
        // alg, issuer, validity, subject, spki }, alg, sig }.
        fn tlv(tag: u8, body: &[u8]) -> Vec<u8> {
            let mut v = vec![tag, u8::try_from(body.len()).unwrap_or(u8::MAX)];
            v.extend_from_slice(body);
            v
        }
        let spki = tlv(0x30, b"key");
        let mut tbs = Vec::new();
        tbs.extend(tlv(0xa0, &tlv(0x02, &[2])));
        tbs.extend(tlv(0x02, &[7]));
        for _ in 0..4 {
            tbs.extend(tlv(0x30, b"x"));
        }
        tbs.extend(spki.clone());
        let mut cert = tlv(0x30, &tbs);
        cert.extend(tlv(0x30, b"alg"));
        cert.extend(tlv(0x03, b"sig"));
        let cert = tlv(0x30, &cert);
        assert_eq!(Certificate::public_key_info(&cert), Some(spki.as_slice()));
        assert_eq!(Certificate::public_key_info(&[0x30, 0x05, 0x30]), None);
    }

    #[test]
    fn a_long_length_is_read_and_an_absurd_one_refused() {
        let mut long = vec![0x04, 0x82, 0x01, 0x00];
        long.extend([7; 256]);
        let (tag, body, whole) = Certificate::element(&long).unwrap();
        assert_eq!((tag, body.len(), whole), (0x04, 256, 260));
        assert_eq!(Certificate::element(&[0x04, 0x85, 1, 1, 1, 1, 1]), None);
        assert_eq!(Certificate::element(&[0x04, 0x80]), None);
    }
}
