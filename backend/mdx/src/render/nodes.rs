//! The Markdown nodes with more to them than a tag: headings, code,
//! lists, references, footnote marks, tables and expressions.

use super::{plain_text, slug, Writer};
use crate::Heading;
use markdown::mdast::{self, AlignKind, Node};

impl<'a> Writer<'a> {
    /// A heading with an id of its own, counted for the contents.
    pub(super) fn heading(&mut self, node: &'a Node, heading: &mdast::Heading) {
        let text = plain_text(node);
        let base = slug(&text);
        let n = self.slugs.entry(base.clone()).or_insert(0);
        let id = if *n == 0 {
            base.clone()
        } else {
            format!("{base}-{n}")
        };
        *n += 1;
        self.headings.push(Heading {
            level: heading.depth,
            text,
            id: id.clone(),
            line: node.position().map_or(0, |p| p.start.line - 1),
        });
        let tag = format!("h{}", heading.depth.clamp(1, 6));
        self.open(&tag, node, &[("id", id)]);
        self.children(node);
        self.close(&tag);
    }

    /// A fenced block, its language kept to a safe class name.
    pub(super) fn code_block(&mut self, node: &'a Node, code: &mdast::Code) {
        self.open("pre", node, &[]);
        let lang = code
            .lang
            .as_deref()
            .map(|l| {
                l.chars()
                    .filter(|ch| ch.is_ascii_alphanumeric() || "+#_.-".contains(*ch))
                    .collect::<String>()
            })
            .filter(|l| !l.is_empty());
        match lang {
            Some(l) => self.raw(&format!(
                "<code class=\"language-{}\">",
                l.to_ascii_lowercase()
            )),
            None => self.raw("<code>"),
        }
        self.text(&code.value);
        self.raw("</code></pre>");
    }

    pub(super) fn list(&mut self, node: &'a Node, list: &'a mdast::List) {
        let tag = if list.ordered { "ol" } else { "ul" };
        let mut attrs = Vec::new();
        if let Some(start) = list.start.filter(|s| list.ordered && *s != 1) {
            attrs.push(("start", start.to_string()));
        }
        let tasks = list
            .children
            .iter()
            .any(|c| matches!(c, Node::ListItem(i) if i.checked.is_some()));
        if tasks {
            attrs.push(("class", "contains-task-list".to_string()));
        }
        self.open(tag, node, &attrs);
        let was = self.tight;
        for item in &list.children {
            let spread = list.spread || matches!(item, Node::ListItem(i) if i.spread);
            self.tight = !spread;
            self.node(item);
        }
        self.tight = was;
        self.close(tag);
    }

    pub(super) fn list_item(&mut self, node: &'a Node, item: &'a mdast::ListItem) {
        match item.checked {
            Some(checked) => {
                self.open("li", node, &[("class", "task-list-item".to_string())]);
                // A glyph rather than an <input>: no document may put a
                // form field on a page, and the glyph survives Pandoc.
                self.raw(if checked {
                    "<span class=\"task-box\" data-checked=\"true\">\u{2611}</span> "
                } else {
                    "<span class=\"task-box\" data-checked=\"false\">\u{2610}</span> "
                });
            }
            None => self.open("li", node, &[]),
        }
        let tight = self.tight;
        for (n, c) in item.children.iter().enumerate() {
            if tight && n > 0 {
                self.raw("\n");
            }
            // Only the item's own paragraphs lose their <p>.
            self.tight = tight && matches!(c, Node::Paragraph(_));
            self.node(c);
        }
        self.tight = tight;
        self.close("li");
    }

    pub(super) fn link_reference(&mut self, node: &'a Node, reference: &mdast::LinkReference) {
        match self
            .definitions
            .get(&reference.identifier.to_lowercase())
            .cloned()
        {
            Some((url, title)) => {
                let href = self.href(node, &url, false);
                let mut attrs = vec![("href", href)];
                if let Some(t) = title {
                    attrs.push(("title", t));
                }
                self.open("a", node, &attrs);
                self.children(node);
                self.close("a");
            }
            None => self.children(node),
        }
    }

    pub(super) fn image_reference(&mut self, node: &'a Node, reference: &mdast::ImageReference) {
        match self
            .definitions
            .get(&reference.identifier.to_lowercase())
            .cloned()
        {
            Some((url, title)) => {
                let src = self.href(node, &url, true);
                self.image(&src, &reference.alt, title.as_deref());
            }
            None => self.text(&reference.alt),
        }
    }

    pub(super) fn table(&mut self, node: &'a Node, table: &'a mdast::Table) {
        self.open("table", node, &[]);
        for (r, row) in table.children.iter().enumerate() {
            if r == 0 {
                self.raw("<thead>");
            } else if r == 1 {
                self.raw("<tbody>");
            }
            self.raw("<tr>");
            let cell = if r == 0 { "th" } else { "td" };
            if let Some(cells) = row.children() {
                for (c, content) in cells.iter().enumerate() {
                    let align = match table.align.get(c) {
                        Some(AlignKind::Left) => Some("left"),
                        Some(AlignKind::Right) => Some("right"),
                        Some(AlignKind::Center) => Some("center"),
                        _ => None,
                    };
                    match align {
                        Some(a) => self.raw(&format!("<{cell} align=\"{a}\">")),
                        None => self.raw(&format!("<{cell}>")),
                    }
                    self.children(content);
                    self.close(cell);
                }
            }
            self.raw("</tr>");
            if r == 0 {
                self.raw("</thead>");
            }
        }
        if table.children.len() > 1 {
            self.raw("</tbody>");
        }
        self.close("table");
    }

    /// `[^id]` as a numbered link, or as text when nothing defines it.
    pub(super) fn footnote_reference(&mut self, footnote: &mdast::FootnoteReference) {
        if !self
            .footnotes
            .iter()
            .any(|(id, _)| *id == footnote.identifier)
        {
            let label = footnote.label.as_deref().unwrap_or(&footnote.identifier);
            self.text(&format!("[^{label}]"));
            return;
        }
        let next = self.footnote_numbers.len() + 1;
        let number = *self
            .footnote_numbers
            .entry(footnote.identifier.clone())
            .or_insert(next);
        let id = slug(&footnote.identifier);
        self.raw(&format!(
            "<sup><a href=\"#fn-{id}\" id=\"fnref-{id}\" class=\"footnote-ref\">{number}</a></sup>"
        ));
    }
}
