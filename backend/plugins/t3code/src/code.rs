//! The code a person signs a copy in with.

use alloc::format;
use alloc::string::{String, ToString};

/// A T3 Connect code, `BGBW-THGW`. The guest is not trusted: a link it
/// prints is never passed on, only made here from a code of this shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Code(String);

impl Code {
    /// Two groups of four capitals or digits.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let fits = |group: &str| {
            let known = |byte: u8| byte.is_ascii_uppercase() || byte.is_ascii_digit();
            group.len() == 4 && group.bytes().all(known)
        };
        let (first, second) = text.split_once('-')?;
        (fits(first) && fits(second)).then(|| Self(text.to_string()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Where it is typed in, already filled.
    #[must_use]
    pub fn url(&self) -> String {
        format!("https://accounts.t3.codes/device?user_code={}", self.0)
    }
}
