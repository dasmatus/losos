//! Reading an authenticator app secret as Authelia keeps it: RFC 4648
//! base32 text, upper case, without padding.

/// The decoder.
pub struct Base32;

impl Base32 {
    /// The bytes `text` stands for, read as the Go library Authelia checks
    /// codes with reads it: spaces around and padding ignored, any case.
    #[must_use]
    pub fn decode(text: &str) -> Option<Vec<u8>> {
        let alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
        let (mut out, mut buffer, mut bits) = (Vec::new(), 0_u32, 0_u32);
        for letter in text.trim().trim_end_matches('=').chars() {
            let value = alphabet.find(letter.to_ascii_uppercase())?;
            buffer = (buffer << 5) | u32::try_from(value).ok()?;
            bits += 5;
            if bits >= 8 {
                bits -= 8;
                out.push(u8::try_from((buffer >> bits) & 0xff).ok()?);
            }
        }
        (!out.is_empty()).then_some(out)
    }
}
