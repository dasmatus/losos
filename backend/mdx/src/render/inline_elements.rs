//! The LosOS components that sit in a table or a line of text: rows and
//! cells, figures, links, buttons, comments, mentions, dates, equations.

use super::{escape, plain_text, Writer};
use markdown::mdast::Node;
use std::collections::BTreeMap;

type Props = BTreeMap<String, String>;

impl<'a> Writer<'a> {
    /// Tables, their rows and cells, figures, charts and references to them.
    pub(super) fn table_element(&mut self, name: &str, node: &'a Node, props: &Props) -> bool {
        match name {
            "Figure" => self.figure(node, props),
            "Table" => self.component_table(node, props),
            "Ref" => self.reference(node, props),
            "ListOfFigures" => self.figure_list(node, props),
            "Chart" => self.chart(node, props),
            "Row" => {
                let was = self.header_row;
                self.header_row = props.contains_key("header");
                self.open("tr", node, &[]);
                self.children(node);
                self.close("tr");
                self.header_row = was;
            }
            "Cell" => {
                let tag = if self.header_row { "th" } else { "td" };
                let mut attrs = Vec::new();
                for (key, attr) in [
                    ("colSpan", "colspan"),
                    ("rowSpan", "rowspan"),
                    ("align", "align"),
                ] {
                    if let Some(value) = props.get(key) {
                        attrs.push((attr, value.clone()));
                    }
                }
                self.open(tag, node, &attrs);
                self.blocks(node);
                self.close(tag);
            }
            _ => return false,
        }
        true
    }

    /// `<Embed>` and `<Button>`: links, the second drawn as LosOS's button
    /// with no script behind it (the page swaps in its own button's classes).
    pub(super) fn link_element(
        &mut self,
        name: &str,
        node: &'a Node,
        props: &Props,
        flow: bool,
    ) -> bool {
        if name != "Embed" && name != "Button" {
            return false;
        }
        let target = props.get("href").cloned().unwrap_or_default();
        let href = self.href(node, &target, false);
        if flow {
            self.raw("<p>");
        }
        if name == "Embed" {
            self.open("a", node, &[("class", "mdx-embed".into()), ("href", href)]);
            match props.get("title") {
                Some(title) => self.text(title),
                None if node.children().is_some_and(|c| !c.is_empty()) => self.children(node),
                None => self.text(&target),
            }
        } else {
            let variant = props.get("variant").map_or("primary", String::as_str);
            let size = props.get("size").map_or("md", String::as_str);
            let class = format!("mdx-button mdx-button-{variant} mdx-button-{size}");
            self.open("a", node, &[("class", class), ("href", href)]);
            let label = plain_text(node);
            let label = label.trim();
            self.text(if label.is_empty() { &target } else { label });
        }
        self.close("a");
        if flow {
            self.raw("</p>");
        }
        true
    }

    /// The rest: comments, equations, mentions, dates and the plain
    /// elements, which are themselves with no attributes.
    pub(super) fn inline_element(&mut self, name: &str, node: &'a Node, props: &Props, flow: bool) {
        let get = |key: &str| props.get(key).cloned().unwrap_or_default();
        match name {
            "Comment" => {
                let mut attrs = vec![
                    ("class", "mdx-comment".to_string()),
                    ("data-comment", get("text")),
                ];
                for (key, attr) in [
                    ("id", "data-comment-id"),
                    ("author", "data-author"),
                    ("date", "data-date"),
                ] {
                    if let Some(value) = props.get(key) {
                        attrs.push((attr, value.clone()));
                    }
                }
                let tag = if flow { "div" } else { "span" };
                self.open(tag, node, &attrs);
                self.children(node);
                self.close(tag);
            }
            "Equation" => {
                let inline = props.contains_key("inline") || !flow;
                self.math(&get("tex"), !inline);
            }
            "Mention" => {
                let login = get("login");
                self.raw(&format!(
                    "<span class=\"mdx-mention\" data-login=\"{}\">@",
                    escape(&login)
                ));
                self.text(&login);
                self.raw("</span>");
            }
            "Date" => {
                let value = get("value");
                let mut attrs = vec![
                    ("class", "mdx-date".to_string()),
                    ("datetime", value.clone()),
                ];
                if let Some(format) = props.get("format") {
                    attrs.push(("data-format", format.clone()));
                }
                self.open("time", node, &attrs);
                let long = props.get("format").is_some_and(|f| f == "long");
                self.text(&crate::date::format(&value, long, self.lang));
                self.close("time");
            }
            "br" => self.raw("<br>"),
            "abbr" => {
                match props.get("title") {
                    Some(title) => self.raw(&format!("<abbr title=\"{}\">", escape(title))),
                    None => self.raw("<abbr>"),
                }
                self.children(node);
                self.close("abbr");
            }
            _ => {
                if flow {
                    self.raw("<p>");
                }
                self.wrap(name, node);
                if flow {
                    self.raw("</p>");
                }
            }
        }
    }
}
