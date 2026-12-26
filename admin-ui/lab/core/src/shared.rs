//! The canvas edited by several people at once (src/lab/canvas/shared.ts).
//! The file's text is one shared text that every editor changes line by
//! line, and whatever anyone changes arrives here as the whole text again.

use crate::diagram::Diagram;
use crate::fail::Fail;
use crate::file::Parsed;
use crate::model::{Canvas, Edge, Node};
use crate::style::Limit;
use alloc::collections::BTreeSet;
use alloc::string::String;
use serde_json::{json, Value};

/// Puts back the commas that two people's edits, merged as text, can lose
/// or double: one too many before a `]` or `}` or after another comma, or
/// none between two values. Strings are left as they are.
pub(crate) struct Repair;

impl Repair {
    fn ends_value(l: char) -> bool {
        matches!(l, '}' | ']' | '"') || l.is_ascii_alphanumeric()
    }

    fn starts_value(c: char) -> bool {
        matches!(c, '{' | '[' | '"' | '-') || c.is_ascii_alphanumeric()
    }

    pub(crate) fn commas(text: &str) -> String {
        let mut out = String::with_capacity(text.len() + 16);
        // The last character outside a string and outside white space, and
        // where it is in `out`; whether white space came after it.
        let mut last: Option<(char, usize)> = None;
        let mut gap = false;
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            if c.is_whitespace() {
                gap = true;
                out.push(c);
                continue;
            }
            match (c, last) {
                (',', Some((',' | '[' | '{', _)) | None) => {
                    gap = false;
                    continue;
                }
                (']' | '}', Some((',', at))) => {
                    out.remove(at);
                }
                _ if Repair::starts_value(c) && gap => {
                    if let Some((_, at)) = last.filter(|(l, _)| Repair::ends_value(*l)) {
                        out.insert(at + 1, ',');
                    }
                }
                _ => {}
            }
            gap = false;
            out.push(c);
            last = Some((c, out.len() - 1));
            if c == '"' {
                Repair::string(&mut chars, &mut out);
                last = Some(('"', out.len() - 1));
            }
        }
        out
    }

    /// The rest of a string, escapes and all, as it is.
    fn string(chars: &mut core::str::Chars<'_>, out: &mut String) {
        let mut escaped = false;
        for s in chars.by_ref() {
            out.push(s);
            if escaped {
                escaped = false;
            } else if s == '\\' {
                escaped = true;
            } else if s == '"' {
                break;
            }
        }
    }
}

impl Diagram {
    /// The shared text as it is now: the canvas read again from it, the
    /// undo history dropped (undo is the room's, per person).
    pub(crate) fn sync(&mut self, text: &str) -> Result<Value, Fail> {
        let mut doc =
            Parsed::from_text(text).or_else(|_| Parsed::from_text(&Repair::commas(text)))?;
        self.adopt_name(&mut doc.extra);
        let mut canvas = Canvas {
            extra: doc.extra.into(),
            ..Canvas::default()
        };
        let mut skipped = 0;
        let mut seen = BTreeSet::new();
        for v in &doc.nodes {
            match Node::read(v) {
                Some(n) if canvas.nodes.len() < Limit::Nodes.get() && seen.insert(n.id.clone()) => {
                    canvas.nodes.push(n.into());
                }
                _ => skipped += 1,
            }
        }
        for v in &doc.edges {
            match Edge::read(v) {
                Some(e)
                    if canvas.edges.len() < Limit::Edges.get()
                        && seen.contains(&e.from_node)
                        && seen.contains(&e.to_node)
                        && seen.insert(e.id.clone()) =>
                {
                    canvas.edges.push(e.into());
                }
                _ => skipped += 1,
            }
        }
        self.canvas = canvas;
        self.history.clear();
        self.dirty = true;
        Ok(json!({ "skipped": skipped }))
    }
}

#[cfg(test)]
mod tests {
    use super::Repair;

    #[test]
    fn puts_back_lost_and_doubled_commas() {
        assert_eq!(Repair::commas("[1,,2,]"), "[1,2]");
        assert_eq!(Repair::commas("{\"a\":1\n\"b\":2}"), "{\"a\":1,\n\"b\":2}");
        assert_eq!(Repair::commas("[\"x,]\"]"), "[\"x,]\"]");
    }
}
