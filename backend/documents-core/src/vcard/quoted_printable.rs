//! vCard 2.1's quoted-printable values.

use alloc::string::String;
use alloc::vec::Vec;

/// A value still encoded.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub(super) struct QuotedPrintable<'a>(&'a str);

impl QuotedPrintable<'_> {
    /// The value as text: UTF-8 unless the line named another charset,
    /// which is then read as Latin-1.
    pub(super) fn text(&self, charset: Option<&str>) -> String {
        let bytes = self.bytes();
        match charset {
            Some(name) if !name.eq_ignore_ascii_case("UTF-8") => {
                bytes.iter().map(|&byte| char::from(byte)).collect()
            }
            _ => String::from_utf8_lossy(&bytes).into_owned(),
        }
    }

    fn bytes(&self) -> Vec<u8> {
        let bytes = self.0.as_bytes();
        let mut out = Vec::with_capacity(bytes.len());
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'=' && i + 2 < bytes.len() {
                if let (Some(high), Some(low)) = (Self::hex(bytes[i + 1]), Self::hex(bytes[i + 2]))
                {
                    out.push(high * 16 + low);
                    i += 3;
                    continue;
                }
            }
            out.push(bytes[i]);
            i += 1;
        }
        out
    }

    fn hex(digit: u8) -> Option<u8> {
        char::from(digit)
            .to_digit(16)
            .and_then(|value| u8::try_from(value).ok())
    }
}
