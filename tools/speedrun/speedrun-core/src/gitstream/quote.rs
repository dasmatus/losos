//! Git's C-style path quoting, both ways.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

/// Undo fast-export's C-style path quoting (`"a\tb\303\251"`).
pub fn unquote_path(text: &str) -> String {
    let text = text.trim();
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
                    let mut v = (c - b'0') as u32;
                    let mut used = 1;
                    while used < 3
                        && i + 1 + used < bytes.len()
                        && (b'0'..=b'7').contains(&bytes[i + 1 + used])
                    {
                        v = v * 8 + (bytes[i + 1 + used] - b'0') as u32;
                        used += 1;
                    }
                    out.push(v as u8);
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

/// Quote a path for fast-import when it cannot ride raw.
pub fn quote_path(path: &str) -> String {
    let needs = path
        .bytes()
        .any(|b| b <= b' ' || b == b'"' || b == b'\\' || b >= 0x7f);
    if !needs {
        return path.to_string();
    }
    let mut out = String::from("\"");
    for &b in path.as_bytes() {
        match b {
            b'\n' => out.push_str("\\n"),
            b'\t' => out.push_str("\\t"),
            b'"' => out.push_str("\\\""),
            b'\\' => out.push_str("\\\\"),
            0x20..=0x7e => out.push(b as char),
            _ => out.push_str(&alloc::format!("\\{:03o}", b)),
        }
    }
    out.push('"');
    out
}
