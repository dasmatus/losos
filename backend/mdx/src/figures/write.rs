//! How the numbered elements are written: `<Figure>`, `<Table>` and
//! `<Chart>` with their numbered captions, `<Ref>` as a link that names
//! the number, and `<ListOfFigures>` as a list of links.

use super::{Entry, Kind};
use crate::render::Writer;
use markdown::mdast::Node;
use std::collections::BTreeMap;

/// A component's props, as `render::Writer::props` checked them.
type Props = BTreeMap<String, String>;

/// What a caption holds besides its label.
enum Caption<'t, 'n> {
    /// A caption prop, as text.
    Text(&'t str),
    /// The caption prop and then the element's children: a picture's
    /// caption written as Markdown inside the `<Figure>`.
    Rich(Option<&'t str>, &'n Node),
}

impl<'a> Writer<'a> {
    /// `<Figure>`: a picture with its caption under it, or, without a
    /// `src`, whatever is inside it (a table, code, a chart) with the
    /// caption above or below as its kind says.
    pub(crate) fn figure(&mut self, node: &'a Node, props: &Props) {
        let entry = self.figures.at(node).cloned();
        let src = props.get("src");
        let has_children = node.children().is_some_and(|c| !c.is_empty());
        if src.is_none() && !has_children {
            self.problem(node, "<Figure> needs a src or something inside it");
            return;
        }
        let kind = match (&entry, src) {
            (Some(e), _) => e.kind,
            (None, Some(_)) => Kind::Figure,
            (None, None) => props
                .get("kind")
                .and_then(|k| Kind::named(k))
                .unwrap_or_else(|| Kind::guessed(node)),
        };
        self.taken(node, entry.as_ref());
        let mut attrs = vec![("class", format!("mdx-figure mdx-figure-{}", kind.name()))];
        if let Some(e) = &entry {
            attrs.push(("id", e.id.clone()));
        }
        self.open("figure", node, &attrs);
        let caption = props.get("caption").map(String::as_str);
        if let Some(src) = src {
            let src = self.href(node, src, true);
            let alt = props.get("alt").cloned().unwrap_or_default();
            self.image(&src, &alt, None);
            if caption.is_some() || has_children {
                self.caption("figcaption", entry.as_ref(), &Caption::Rich(caption, node));
            }
        } else {
            let text = Caption::Text(caption.unwrap_or_default());
            let shown = caption.is_some();
            if shown && kind.caption_first() {
                self.caption("figcaption", entry.as_ref(), &text);
            }
            self.blocks(node);
            if shown && !kind.caption_first() {
                self.caption("figcaption", entry.as_ref(), &text);
            }
        }
        self.close("figure");
    }

    /// `<Table>`: its rows, with the caption on top.
    pub(crate) fn component_table(&mut self, node: &'a Node, props: &Props) {
        let entry = self.figures.at(node).cloned();
        self.taken(node, entry.as_ref());
        let mut attrs = vec![("class", "mdx-table".to_string())];
        if let Some(e) = &entry {
            attrs.push(("id", e.id.clone()));
        }
        self.open("table", node, &attrs);
        if let Some(c) = props.get("caption") {
            self.caption("caption", entry.as_ref(), &Caption::Text(c));
        }
        self.raw("<tbody>");
        self.children(node);
        self.raw("</tbody>");
        self.close("table");
    }

    /// `<Chart>`: the sheet's address for the page to draw from, and the
    /// title as a numbered caption.
    pub(crate) fn chart(&mut self, node: &'a Node, props: &Props) {
        let entry = self.figures.at(node).cloned();
        self.taken(node, entry.as_ref());
        let src = props.get("src").cloned().unwrap_or_default();
        let href = self.href(node, &src, true);
        let kind = props.get("type").cloned().unwrap_or_else(|| "bar".into());
        let mut attrs = vec![
            ("class", "mdx-chart".to_string()),
            ("data-src", href),
            ("data-type", kind),
        ];
        if let Some(r) = props.get("range") {
            attrs.push(("data-range", r.clone()));
        }
        if let Some(e) = &entry {
            attrs.push(("id", e.id.clone()));
        }
        self.open("figure", node, &attrs);
        if let Some(t) = props.get("title") {
            self.caption("figcaption", entry.as_ref(), &Caption::Text(t));
        }
        self.close("figure");
    }

    /// `<Ref to>`: a link to a numbered item, named by its number.
    pub(crate) fn reference(&mut self, node: &'a Node, props: &Props) {
        let to = props.get("to").cloned().unwrap_or_default();
        if let Some(e) = self.figures.find(&to).cloned() {
            let attrs = [
                ("class", "mdx-ref".to_string()),
                ("href", format!("#{}", e.id)),
                ("data-kind", e.kind.name().to_string()),
            ];
            self.open("a", node, &attrs);
            self.text(&e.label(self.lang));
            self.close("a");
        } else {
            self.problem(node, format!("no figure, table or listing has the id {to}"));
            self.raw("<span class=\"mdx-ref is-missing\">");
            self.text(&to);
            self.raw("</span>");
        }
    }

    /// `<ListOfFigures>`: every numbered item of a kind, with its caption,
    /// each a link to it.
    pub(crate) fn figure_list(&mut self, node: &'a Node, props: &Props) {
        let kind = props
            .get("kind")
            .and_then(|k| Kind::named(k))
            .unwrap_or(Kind::Figure);
        let attrs = [
            ("class", "mdx-lof".to_string()),
            ("data-kind", kind.name().to_string()),
        ];
        self.open("nav", node, &attrs);
        if let Some(t) = props.get("title") {
            self.raw("<p class=\"mdx-lof-title\">");
            self.text(t);
            self.raw("</p>");
        }
        let entries: Vec<Entry> = self.figures.of_kind(kind).cloned().collect();
        self.raw("<ol>");
        for e in entries {
            self.raw(&format!(
                "<li><a href=\"#{}\">",
                crate::render::escape(&e.id)
            ));
            self.raw("<span class=\"mdx-caption-label\">");
            self.text(&format!("{}:", e.label(self.lang)));
            self.raw("</span> ");
            self.text(&e.caption);
            self.raw("</a></li>");
        }
        self.raw("</ol>");
        self.close("nav");
    }

    /// A caption, its label first when the item is numbered.
    fn caption(&mut self, tag: &str, entry: Option<&Entry>, body: &Caption<'_, 'a>) {
        self.raw(&format!("<{tag}>"));
        if let Some(e) = entry {
            self.raw("<span class=\"mdx-caption-label\">");
            self.text(&format!("{}:", e.label(self.lang)));
            self.raw("</span> ");
        }
        match body {
            Caption::Text(t) => self.text(t),
            Caption::Rich(text, node) => {
                if let Some(t) = text {
                    self.text(t);
                }
                self.blocks(node);
            }
        }
        self.close(tag);
    }

    /// A problem when the id the author asked for went to an earlier item.
    fn taken(&mut self, node: &Node, entry: Option<&Entry>) {
        if let Some(asked) = entry.and_then(|e| e.taken.as_ref()) {
            self.problem(node, format!("the id {asked} is already used"));
        }
    }
}
