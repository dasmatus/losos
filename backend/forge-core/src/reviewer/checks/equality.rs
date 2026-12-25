//! Comparisons that convert first, in JavaScript and TypeScript.

use alloc::format;
use alloc::string::ToString;

use super::{Code, Lead};

/// The check for `==` and `!=`.
pub(super) struct Equality;

impl Equality {
    /// `==` and `!=`, which convert before they compare. `== null` is the one
    /// common use on purpose and is left alone.
    pub(super) fn check(number: u32, text: &str) -> Option<Lead> {
        let code = Code::part(text, "TypeScript");
        let bytes = code.as_bytes();
        let mut i = 0;
        while i + 1 < bytes.len() {
            let two = &bytes[i..i + 2];
            if (two == b"==" || two == b"!=")
                && bytes.get(i + 2) != Some(&b'=')
                && (i == 0 || !matches!(bytes[i - 1], b'=' | b'!' | b'<' | b'>'))
            {
                let after = code[i + 2..].trim_start();
                if after.starts_with("null") {
                    i += 2;
                    continue;
                }
                let op = if two == b"==" { "==" } else { "!=" };
                let strict = if op == "==" { "===" } else { "!==" };
                let mut found = Lead::new(
                    number,
                    "loose-equality",
                    format!(
                        "`{op}` converts both sides before it compares, so `\"1\" {op} 1` is {}. Use `{strict}`.",
                        if op == "==" { "true" } else { "false" }
                    ),
                );
                let mut fixed = code.to_string();
                fixed.replace_range(i..i + 2, strict);
                found.suggestion = Some(fixed);
                return Some(found);
            }
            i += 1;
        }
        None
    }
}
