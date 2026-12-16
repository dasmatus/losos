//! Git's C-style path quoting, both ways.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use core::fmt::Write;

pub trait PathQuoting {
    /// Undo fast-export's C-style path quoting (`"a\tb\303\251"`).
    fn unquote_path(&self) -> String;

    /// Quote a path for fast-import when it cannot ride raw.
    fn quote_path(&self) -> String;
}

impl PathQuoting for str {
    fn unquote_path(&self) -> String {
        let text = self.trim();
        let Some(inner) = text.strip_prefix('"').and_then(|t| t.strip_suffix('"')) else {
            return text.to_string();
        };
        let bytes = inner.as_bytes();
        let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'\\' && i + 1 < bytes.len() {
                match bytes[i + 1] {
                    b'n' => out.push(b'\n'),
                    b't' => out.push(b'\t'),
                    b'"' => out.push(b'"'),
                    b'\\' => out.push(b'\\'),
                    c if (b'0'..=b'7').contains(&c) => {
                        let mut v = c - b'0';
                        let mut used = 1;
                        while used < 3
                            && i + 1 + used < bytes.len()
                            && (b'0'..=b'7').contains(&bytes[i + 1 + used])
                        {
                            // Git writes at most \377; wrapping keeps the low byte as before.
                            v = v.wrapping_mul(8).wrapping_add(bytes[i + 1 + used] - b'0');
                            used += 1;
                        }
                        out.push(v);
                        i += 1 + used; // the backslash plus its digits
                        continue;
                    }
                    c => out.push(c),
                }
                i += 2;
            } else {
                out.push(bytes[i]);
                i += 1;
            }
        }
        match String::from_utf8(out) {
            Ok(s) => s,
            Err(e) => String::from_utf8_lossy(e.as_bytes()).into_owned(),
        }
    }

    fn quote_path(&self) -> String {
        let needs = self
            .bytes()
            .any(|b| b <= b' ' || b == b'"' || b == b'\\' || b >= 0x7f);
        if !needs {
            return self.to_string();
        }
        let mut out = String::from("\"");
        for &b in self.as_bytes() {
            match b {
                b'\n' => out.push_str("\\n"),
                b'\t' => out.push_str("\\t"),
                b'"' => out.push_str("\\\""),
                b'\\' => out.push_str("\\\\"),
                0x20..=0x7e => out.push(b as char),
                _ => {
                    let _ = write!(out, "\\{b:03o}");
                }
            }
        }
        out.push('"');
        out
    }
}
