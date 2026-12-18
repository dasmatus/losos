//! The LosOS components written out as HTML: the dispatch, and the ones
//! that hold blocks (`<Callout>`, `<Tabs>`, `<Slide>`, `<Header>` …).

use super::{Writer, RESERVED, TOC_MARK};
use crate::components;
use markdown::mdast::Node;
use std::collections::BTreeMap;

type Props = BTreeMap<String, String>;

impl<'a> Writer<'a> {
    pub(super) fn jsx(&mut self, node: &'a Node) {
        let Some(name) = Self::jsx_name(node) else {
            return self.children(node);
        };
        if name.starts_with(RESERVED) {
            if let Some(hook) = self.hook {
                if hook.element(self, name, node) {
                    return;
                }
            }
            return self.children(node);
        }
        let Some(component) = components::find(name) else {
            self.problem(node, format!("<{name}> is not a LosOS component"));
            return self.children(node);
        };
        let Some(props) = self.props(node, component) else {
            return self.children(node);
        };
        let flow = matches!(node, Node::MdxJsxFlowElement(_));
        let done = self.titled_element(name, node, &props)
            || self.container_element(name, node, &props)
            || self.table_element(name, node, &props)
            || self.link_element(name, node, &props, flow)
            || self.tracker_element(name, node, &props, flow);
        if !done {
            self.inline_element(component.name, node, &props, flow);
        }
    }

    /// `<Callout>`, `<Details>` and `<Tab>`: blocks under a title.
    fn titled_element(&mut self, name: &str, node: &'a Node, props: &Props) -> bool {
        match name {
            "Callout" => {
                let kind = props.get("type").cloned().unwrap_or_else(|| "note".into());
                self.open(
                    "aside",
                    node,
                    &[
                        ("class", format!("callout callout-{kind}")),
                        ("data-callout", kind.clone()),
                    ],
                );
                if let Some(title) = props.get("title") {
                    self.raw("<p class=\"callout-title\">");
                    self.text(title);
                    self.raw("</p>");
                }
                self.blocks(node);
                self.close("aside");
            }
            "Details" => {
                let mut attrs = vec![("class", "mdx-details".to_string())];
                if props.contains_key("open") {
                    attrs.push(("open", String::new()));
                }
                self.open("details", node, &attrs);
                self.raw("<summary>");
                self.text(props.get("summary").map_or("Details", String::as_str));
                self.raw("</summary>");
                self.blocks(node);
                self.close("details");
            }
            "Tab" => {
                let label = props.get("label").cloned().unwrap_or_default();
                self.open(
                    "section",
                    node,
                    &[("class", "mdx-tab".into()), ("data-label", label.clone())],
                );
                self.raw("<p class=\"mdx-tab-label\"><strong>");
                self.text(&label);
                self.raw("</strong></p>");
                self.blocks(node);
                self.close("section");
            }
            _ => return false,
        }
        true
    }

    /// The elements that only wrap blocks or mark a place on the page.
    fn container_element(&mut self, name: &str, node: &'a Node, props: &Props) -> bool {
        let (tag, mut attrs) = match name {
            "Columns" => ("div", vec![("class", "mdx-columns".to_string())]),
            "Column" => ("div", vec![("class", "mdx-column".to_string())]),
            "Tabs" => ("div", vec![("class", "mdx-tabs".to_string())]),
            "Slide" => ("section", vec![("class", "mdx-slide".to_string())]),
            "Notes" => ("aside", vec![("class", "mdx-speaker-notes".into())]),
            "Header" => ("header", vec![("class", "mdx-page-header".into())]),
            "Footer" => ("footer", vec![("class", "mdx-page-footer".into())]),
            "LetterPart" => {
                // A block a letter template places on the first page (the
                // address window, the info block); its front matter says where.
                let part = props.get("part").cloned().unwrap_or_default();
                let class = format!("letter-part letter-{part}");
                ("div", vec![("class", class), ("data-letter-part", part)])
            }
            "PageBreak" => {
                self.raw("<div class=\"page-break\"></div>");
                return true;
            }
            "PageNumber" => {
                self.raw("<span class=\"mdx-page-number\"></span>");
                return true;
            }
            "TableOfContents" => {
                self.open("nav", node, &[("class", "mdx-toc".into())]);
                if let Some(title) = props.get("title") {
                    self.raw("<p class=\"mdx-toc-title\">");
                    self.text(title);
                    self.raw("</p>");
                }
                // Filled in once every heading is known.
                self.raw(TOC_MARK);
                self.close("nav");
                return true;
            }
            _ => return false,
        };
        if name == "Slide" {
            if let Some(layout) = props.get("layout") {
                attrs.push(("data-layout", layout.clone()));
            }
        }
        self.open(tag, node, &attrs);
        self.blocks(node);
        self.close(tag);
        true
    }
}
