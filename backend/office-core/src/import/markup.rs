//! A part's XML rewritten so a browser's HTML parser keeps its structure.

use alloc::string::String;

/// Rewrites XML into HTML-compatible custom elements.
pub(super) struct Markup;

impl Markup {
    /// XML declarations, doctypes and processing instructions are dropped; a
    /// `prefix:` in an element name becomes `prefix-` so `DOMParser` keeps the
    /// structure as an HTML custom element. Entities are left for it to decode.
    pub(super) fn normalize(xml: &str) -> String {
        let bytes = xml.as_bytes();
        let mut out = String::with_capacity(xml.len());
        let mut at = 0;
        while at < bytes.len() {
            if bytes[at] != b'<' {
                let ch = xml[at..].chars().next().unwrap_or('\u{FFFD}');
                out.push(ch);
                at += ch.len_utf8();
                continue;
            }
            if xml[at..].starts_with("<?") {
                at = Self::skip_until(xml, at, "?>").unwrap_or(bytes.len());
                continue;
            }
            if xml[at..].starts_with("<!--") {
                at = Self::skip_until(xml, at, "-->").unwrap_or(bytes.len());
                continue;
            }
            if xml[at..].starts_with("<!DOCTYPE") || xml[at..].starts_with("<!doctype") {
                at = Self::skip_doctype(xml, at);
                continue;
            }
            if xml[at..].starts_with("<!") {
                at = Self::skip_tag(xml, at).unwrap_or(bytes.len());
                continue;
            }
            let Some(end) = Self::skip_tag(xml, at) else {
                out.push_str(&xml[at..]);
                break;
            };
            let tag = &xml[at + 1..end];
            let normalized = Self::normalize_tag(tag);
            out.push('<');
            out.push_str(&normalized);
            out.push('>');
            at = end + 1;
        }
        out
    }

    fn skip_until(xml: &str, from: usize, needle: &str) -> Option<usize> {
        xml[from..]
            .find(needle)
            .map(|end| from + end + needle.len())
    }

    fn skip_doctype(xml: &str, from: usize) -> usize {
        let mut quote = None;
        let mut depth = 0usize;
        for (offset, ch) in xml[from..].char_indices() {
            if let Some(open) = quote {
                if ch == open {
                    quote = None;
                }
                continue;
            }
            match ch {
                '\'' | '"' => quote = Some(ch),
                '[' => depth += 1,
                ']' => depth = depth.saturating_sub(1),
                '>' if depth == 0 => return from + offset + 1,
                _ => {}
            }
        }
        xml.len()
    }

    fn skip_tag(xml: &str, from: usize) -> Option<usize> {
        let mut quote = None;
        for (offset, ch) in xml[from..].char_indices() {
            if let Some(open) = quote {
                if ch == open {
                    quote = None;
                }
                continue;
            }
            match ch {
                '\'' | '"' => quote = Some(ch),
                '>' => return Some(from + offset),
                _ => {}
            }
        }
        None
    }

    fn normalize_tag(tag: &str) -> String {
        let closing = tag.starts_with('/');
        let body = tag.strip_prefix('/').unwrap_or(tag);
        let self_closing = body.trim_end().ends_with('/');
        let body = body.trim_end().trim_end_matches('/');
        let (name, attrs) = match body.find(char::is_whitespace) {
            Some(end) => (&body[..end], &body[end..]),
            None => (body, ""),
        };
        let name = name.replace(':', "-");
        let attrs = attrs
            .replace("r:id=", "data-r-id=")
            .replace("r:embed=", "data-r-embed=");
        let mut out = String::new();
        if closing {
            out.push('/');
        }
        out.push_str(&name);
        out.push_str(&attrs);
        if self_closing && !closing {
            out.push_str("></");
            out.push_str(&name);
        }
        out
    }

    pub(super) fn embedded(xml: &str) -> String {
        let normalized = Self::normalize(xml);
        let bytes = normalized.as_bytes();
        let mut out = String::with_capacity(normalized.len());
        let mut at = 0;
        while at < bytes.len() {
            if bytes[at] == b'<' && at + 1 < bytes.len() && bytes[at + 1] == b'/' {
                let rest = &normalized[at + 2..];
                let closing = ["template", "section", "main"].iter().find(|tag| {
                    rest.get(..tag.len())
                        .is_some_and(|name| name.eq_ignore_ascii_case(tag))
                });
                if let Some(tag) = closing {
                    out.push_str("&lt;/");
                    out.push_str(tag);
                    at += 2 + tag.len();
                    continue;
                }
            }
            let ch = normalized[at..].chars().next().unwrap_or('\u{FFFD}');
            out.push(ch);
            at += ch.len_utf8();
        }
        out
    }
}

#[cfg(test)]
mod tests;
