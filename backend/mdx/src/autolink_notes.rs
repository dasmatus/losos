//! An address followed by a footnote, `https://example.com[^1]`, reads
//! on GitHub as a link and then the footnote. markdown-rs takes `[^1` into
//! the address instead, so the link goes nowhere and the footnote is lost.
//! This pass gives the footnote back when the document defines it.

use markdown::mdast::{FootnoteReference, Node, Text};
use markdown::unist::{Point, Position};
use std::collections::HashSet;

/// The footnotes a document defines, and the pass that uses them.
pub(crate) struct AutolinkNotes {
    defined: HashSet<String>,
}

impl AutolinkNotes {
    /// Gives back every footnote an address swallowed in `tree`.
    pub(crate) fn split(tree: &mut Node) {
        let mut defined = HashSet::new();
        Self::collect(tree, &mut defined);
        if !defined.is_empty() {
            Self { defined }.walk(tree);
        }
    }

    fn collect(node: &Node, defined: &mut HashSet<String>) {
        if let Node::FootnoteDefinition(d) = node {
            defined.insert(d.identifier.to_lowercase());
        }
        for child in node.children().into_iter().flatten() {
            Self::collect(child, defined);
        }
    }

    fn walk(&self, node: &mut Node) {
        let Some(children) = node.children_mut() else {
            return;
        };
        let mut i = 0;
        while i < children.len() {
            if let Some(parts) = self.parts(children, i) {
                let taken = usize::from(matches!(children.get(i + 1), Some(Node::Text(_))));
                children.splice(i..=i + taken, parts);
            }
            self.walk(&mut children[i]);
            i += 1;
        }
    }

    /// Whether the link was a bare address in the text: its source is as
    /// long as its address. `<https://a[^1]>` and `[x](x)` are longer and
    /// mean what they say, so they keep their address whole.
    fn bare(link: &markdown::mdast::Link) -> bool {
        link.position
            .as_ref()
            .is_some_and(|p| p.end.offset - p.start.offset == link.url.len())
    }

    /// The link at `i` and its next text, split into the link, the
    /// footnote and what is left, or None when there is nothing to split.
    fn parts(&self, children: &[Node], i: usize) -> Option<Vec<Node>> {
        let Node::Link(link) = &children[i] else {
            return None;
        };
        let [Node::Text(shown)] = link.children.as_slice() else {
            return None;
        };
        let cut = link.url.find("[^")?;
        if shown.value != link.url || !Self::bare(link) {
            return None;
        }
        let after = match children.get(i + 1) {
            Some(Node::Text(t)) => t.value.as_str(),
            _ => "",
        };
        let rest = format!("{}{after}", &link.url[cut..]);
        let close = rest.find(']')?;
        let label = &rest[2..close];
        if label.is_empty()
            || label.contains(char::is_whitespace)
            || !self.defined.contains(&label.to_lowercase())
        {
            return None;
        }
        let address = &link.url[..cut];
        let start = link.position.as_ref().map(|p| p.start.clone());
        let at = |by: usize| {
            start
                .as_ref()
                .map(|s| Point::new(s.line, s.column + by, s.offset + by))
        };
        let span = |from: usize, to: usize| match (at(from), at(to)) {
            (Some(a), Some(b)) => Some(Position { start: a, end: b }),
            _ => None,
        };
        let mut out_link = link.clone();
        out_link.url = address.to_string();
        out_link.children = vec![Node::Text(Text {
            value: address.to_string(),
            position: span(0, cut),
        })];
        out_link.position = span(0, cut);
        let mut parts = vec![
            Node::Link(out_link),
            Node::FootnoteReference(FootnoteReference {
                identifier: label.to_lowercase(),
                label: Some(label.to_string()),
                position: span(cut, cut + close + 1),
            }),
        ];
        let tail = &rest[close + 1..];
        if !tail.is_empty() {
            let end = match children.get(i + 1) {
                Some(Node::Text(t)) => t.position.as_ref().map(|p| p.end.clone()),
                _ => None,
            };
            parts.push(Node::Text(Text {
                value: tail.to_string(),
                position: match (at(cut + close + 1), end) {
                    (Some(a), Some(b)) => Some(Position { start: a, end: b }),
                    _ => None,
                },
            }));
        }
        Some(parts)
    }
}

#[cfg(test)]
mod tests {
    use crate::{render, Flavour, Plain};

    #[test]
    fn an_address_gives_its_footnote_back() {
        let doc = "see https://losos.dasmat.us[^1] now\n\n[^1]: Handbook\n";
        let html = render(doc, Flavour::Mdx, &Plain).unwrap().html;
        assert!(html.contains("href=\"https://losos.dasmat.us\""), "{html}");
        assert!(html.contains(">https://losos.dasmat.us</a>"), "{html}");
        assert!(html.contains("fn-1"), "{html}");
        assert!(html.contains("</sup> now"), "{html}");
    }

    #[test]
    fn an_explicit_link_keeps_its_whole_address() {
        let doc = "see <https://example.com/a[^1]> now\n\n[^1]: Note\n";
        let html = render(doc, Flavour::Md, &Plain).unwrap().html;
        assert!(
            html.contains("href=\"https://example.com/a[^1]\""),
            "{html}"
        );
    }

    #[test]
    fn an_undefined_note_is_left_alone() {
        let doc = "see https://losos.dasmat.us[^x]\n";
        let html = render(doc, Flavour::Mdx, &Plain).unwrap().html;
        assert!(!html.contains("fn-"), "{html}");
    }
}
