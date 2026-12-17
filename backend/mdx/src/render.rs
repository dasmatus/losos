//! mdast to HTML. Every tag and attribute the output can hold is written
//! here, by name; the document supplies only text, which is escaped, and
//! the strings the component table lets through. sanitize.rs then checks
//! the result once more.

use crate::components;
use crate::{Flavour, Heading, Link, Parsed, Place, Problem, Resolver};
use markdown::mdast::{self, AttributeContent, AttributeValue, Node};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

mod elements;
mod inline_elements;
mod nodes;
mod props;

/// The namespace Notes' own syntax is written in, by a pass over the tree.
/// An author may not use it.
pub const RESERVED: &str = "losos:";

/// Deeper than this, elements are drawn as text. `parse` already refuses a
/// tree past `MAX_NESTING`; this holds for what a pass adds after it.
const MAX_DEPTH: usize = crate::MAX_NESTING + 28;

/// Draws the reserved `losos:` elements a pass put in the tree.
pub trait Hook {
    /// Writes `node`, a reserved element named `name`, and says whether it
    /// did. One it does not know is drawn as its children.
    fn element<'a>(&self, w: &mut Writer<'a>, name: &str, node: &'a Node) -> bool;
}

pub(crate) struct Output {
    pub html: String,
    pub headings: Vec<Heading>,
    pub links: Vec<Link>,
    pub problems: Vec<Problem>,
}

/// The HTML being written, handed to a [`Hook`].
pub struct Writer<'a> {
    out: String,
    flavour: Flavour,
    resolver: &'a dyn Resolver,
    hook: Option<&'a dyn Hook>,
    attributes: &'a BTreeMap<(usize, String), Vec<(String, String)>>,
    definitions: HashMap<String, (String, Option<String>)>,
    footnotes: Vec<(String, &'a mdast::FootnoteDefinition)>,
    footnote_numbers: HashMap<String, usize>,
    pub(crate) slugs: HashMap<String, usize>,
    headings: Vec<Heading>,
    links: Vec<Link>,
    problems: Vec<Problem>,
    depth: usize,
    /// In a tight list, a paragraph is written without its `<p>`.
    tight: bool,
    /// Inside `<Row header>`, cells are `<th>`.
    header_row: bool,
    /// What a `<Date>` or a caption's label is written in: `en`, `sk` or `de`.
    pub(crate) lang: &'static str,
    /// The numbered figures, tables and listings, counted before writing.
    pub(crate) figures: crate::figures::Numbering,
}

/// Where `<TableOfContents>` puts the headings, once they are all known.
const TOC_MARK: &str = "<!--losos-toc-->";

pub(crate) fn render(
    parsed: &Parsed,
    resolver: &dyn Resolver,
    hook: Option<&dyn Hook>,
    lang: &'static str,
) -> Output {
    let figures = crate::figures::Numbering::count(&parsed.tree);
    let mut w = Writer {
        out: String::new(),
        flavour: parsed.flavour,
        resolver,
        hook,
        attributes: &parsed.attributes,
        definitions: HashMap::new(),
        footnotes: Vec::new(),
        footnote_numbers: HashMap::new(),
        slugs: figures.ids().map(|id| (id.to_string(), 1)).collect(),
        headings: Vec::new(),
        links: Vec::new(),
        problems: Vec::new(),
        depth: 0,
        tight: false,
        header_row: false,
        lang,
        figures,
    };
    w.collect(&parsed.tree);
    w.node(&parsed.tree);
    w.footnote_section();
    if w.out.contains(TOC_MARK) {
        let toc = toc(&w.headings);
        w.out = w.out.replace(TOC_MARK, &toc);
    }
    Output {
        html: w.out,
        headings: w.headings,
        links: w.links,
        problems: w.problems,
    }
}

/// Refuses the reserved namespace in what an author wrote: such an element
/// becomes a fragment (its children stay) and a problem.
pub(crate) fn refuse_reserved(node: &mut Node, problems: &mut Vec<Problem>) {
    let (name, position) = match node {
        Node::MdxJsxFlowElement(e) => (&mut e.name, e.position.as_ref()),
        Node::MdxJsxTextElement(e) => (&mut e.name, e.position.as_ref()),
        _ => (&mut None, None),
    };
    if name.as_deref().is_some_and(|n| n.starts_with(RESERVED)) {
        problems.push(Problem {
            place: place(position),
            message: format!(
                "<{}> is reserved for LosOS",
                name.as_deref().unwrap_or_default()
            ),
        });
        *name = None;
    }
    if let Some(children) = node.children_mut() {
        for child in children {
            refuse_reserved(child, problems);
        }
    }
}

fn place(position: Option<&markdown::unist::Position>) -> Place {
    position
        .map(|p| Place {
            line: p.start.line,
            column: p.start.column,
        })
        .unwrap_or_default()
}

/// Text for HTML, inside an element or a quoted attribute.
pub(crate) fn escape(text: &str) -> String {
    let mut s = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => s.push_str("&amp;"),
            '<' => s.push_str("&lt;"),
            '>' => s.push_str("&gt;"),
            '"' => s.push_str("&quot;"),
            '\'' => s.push_str("&#39;"),
            _ => s.push(c),
        }
    }
    s
}

/// A heading's id, the way GitHub and Obsidian make one: lower case, words
/// joined by `-`, punctuation dropped.
pub(crate) fn slug(text: &str) -> String {
    let mut s = String::new();
    for c in text.trim().chars() {
        if c.is_alphanumeric() || c == '_' || c == '-' {
            s.extend(c.to_lowercase());
        } else if c.is_whitespace() {
            s.push('-');
        }
    }
    s
}

/// The text of a node and everything under it.
pub(crate) fn plain_text(node: &Node) -> String {
    match node {
        Node::Text(t) => t.value.clone(),
        Node::InlineCode(c) => c.value.clone(),
        Node::InlineMath(m) => m.value.clone(),
        Node::Image(i) => i.alt.clone(),
        _ => node
            .children()
            .map(|c| c.iter().map(plain_text).collect())
            .unwrap_or_default(),
    }
}

fn external(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:")
}

/// Whether a URL names a scheme (`x:` before any `/`, `?` or `#`).
fn has_scheme(url: &str) -> bool {
    match url.find(':') {
        Some(i) => !url[..i].contains(['/', '?', '#']),
        None => false,
    }
}

fn is_note(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    [".md", ".mdx", ".note", ".paper", ".slides", ".tmplt"]
        .iter()
        .any(|e| lower.ends_with(e))
}

impl<'a> Writer<'a> {
    /// The resolver the caller passed.
    #[must_use]
    pub fn resolver(&self) -> &'a dyn Resolver {
        self.resolver
    }

    /// Writes HTML as it is. The allowlist still runs over all of it.
    pub fn raw(&mut self, html: &str) {
        self.out.push_str(html);
    }

    /// Writes text, escaped.
    pub fn text(&mut self, text: &str) {
        self.out.push_str(&escape(text));
    }

    /// Writes a node's children.
    pub fn children(&mut self, node: &'a Node) {
        if let Some(children) = node.children() {
            for c in children {
                self.node(c);
            }
        }
    }

    /// Records a link or embed for the result's `links`.
    pub fn link_found(&mut self, target: &str, embed: bool) {
        self.links.push(Link {
            target: target.to_string(),
            embed,
            external: external(target),
        });
    }

    /// An equation as `MathML`, drawn by the browser with no script. One
    /// math-core cannot read stays TeX, as text: a typo in an equation is
    /// not a refusal, and an export still goes through.
    pub fn math(&mut self, tex: &str, block: bool) {
        if let Ok(m) = crate::math::mathml(tex, block) {
            self.raw(&m);
        } else {
            if block {
                self.raw("<pre><code class=\"language-math math-display\">");
            } else {
                self.raw("<code class=\"language-math math-inline\">");
            }
            self.text(tex);
            self.raw(if block { "</code></pre>" } else { "</code>" });
        }
    }

    /// Records a problem at a node.
    pub fn problem(&mut self, node: &Node, message: impl Into<String>) {
        self.problems.push(Problem {
            place: place(node.position()),
            message: message.into(),
        });
    }

    /// A string attribute of a JSX element, as written.
    #[must_use]
    pub fn attr(node: &Node, name: &str) -> Option<String> {
        jsx_attributes(node)?.iter().find_map(|a| match a {
            AttributeContent::Property(p) if p.name == name => match &p.value {
                Some(AttributeValue::Literal(v)) => Some(v.clone()),
                None => Some(String::new()),
                _ => None,
            },
            _ => None,
        })
    }

    /// Opens a tag with the attributes a pass added for `node`.
    pub(crate) fn open(&mut self, tag: &str, node: &Node, attrs: &[(&str, String)]) {
        self.out.push('<');
        self.out.push_str(tag);
        let mut class: Vec<String> = Vec::new();
        for (k, v) in attrs {
            if *k == "class" {
                class.push(v.clone());
            } else {
                let _ = write!(self.out, " {k}=\"{}\"", escape(v));
            }
        }
        let start = node.position().map(|p| p.start.offset);
        if let Some(extra) = start.and_then(|s| self.attributes.get(&(s, tag.to_string()))) {
            for (k, v) in extra {
                if k == "class" {
                    class.push(v.clone());
                } else if k == "id"
                    || k.starts_with("data-")
                        && k.len() > 5
                        && k[5..].bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
                {
                    let _ = write!(self.out, " {k}=\"{}\"", escape(v));
                }
            }
        }
        if !class.is_empty() {
            let _ = write!(self.out, " class=\"{}\"", escape(&class.join(" ")));
        }
        self.out.push('>');
    }

    pub(crate) fn close(&mut self, tag: &str) {
        let _ = write!(self.out, "</{tag}>");
    }

    /// Definitions and footnotes, gathered before writing, since a
    /// reference may come before what it names.
    fn collect(&mut self, node: &'a Node) {
        match node {
            Node::Definition(d) => {
                self.definitions
                    .entry(d.identifier.to_lowercase())
                    .or_insert((d.url.clone(), d.title.clone()));
            }
            Node::FootnoteDefinition(f)
                if !self.footnotes.iter().any(|(id, _)| *id == f.identifier) =>
            {
                self.footnotes.push((f.identifier.clone(), f));
            }
            _ => {}
        }
        if let Some(children) = node.children() {
            for c in children {
                self.collect(c);
            }
        }
    }

    /// Where a link goes: a scheme or `#` as written, a note through the
    /// resolver, anything else as a file. A scheme other than http, https
    /// or mailto is a problem; the allowlist drops the URL either way.
    pub(crate) fn href(&mut self, node: &Node, url: &str, embed: bool) -> String {
        self.link_found(url, embed);
        if has_scheme(url.trim()) && !external(url.trim()) {
            self.problem(node, format!("{url} is not a link a page may follow"));
            // Not left to the allowlist: a data-* attribute is not a URL to
            // it, and a page reads <Chart>'s source from one.
            return "#".to_string();
        }
        if url.starts_with('#') || has_scheme(url) {
            return url.to_string();
        }
        let (path, sub) = url.split_once('#').unwrap_or((url, ""));
        if !embed && is_note(path) {
            if let Some(p) = self.resolver.note(path) {
                return self.resolver.href(&p, sub);
            }
            return url.to_string();
        }
        self.resolver.file(path).unwrap_or_else(|| url.to_string())
    }

    pub(crate) fn node(&mut self, node: &'a Node) {
        if self.depth >= MAX_DEPTH {
            if self.depth == MAX_DEPTH {
                self.problem(node, "nested too deep; the rest is shown as text");
            }
            self.text(&plain_text(node));
            return;
        }
        self.depth += 1;
        self.node_inner(node);
        self.depth -= 1;
    }

    fn node_inner(&mut self, node: &'a Node) {
        match node {
            Node::Root(_) => {
                self.refuse_esm(node);
                self.blocks(node);
            }
            Node::Paragraph(_) => {
                if self.tight || only_blocks(node) {
                    self.children(node);
                } else {
                    self.open("p", node, &[]);
                    self.children(node);
                    self.close("p");
                }
            }
            Node::Heading(h) => self.heading(node, h),
            Node::Text(t) => self.text(&t.value),
            Node::Emphasis(_) => self.wrap("em", node),
            Node::Strong(_) => self.wrap("strong", node),
            Node::Delete(_) => self.wrap("del", node),
            Node::Break(_) => self.raw("<br>"),
            Node::ThematicBreak(_) => self.raw("<hr>"),
            Node::InlineCode(c) => {
                self.raw("<code>");
                self.text(&c.value);
                self.raw("</code>");
            }
            Node::Code(c) => self.code_block(node, c),
            Node::InlineMath(m) => self.math(&m.value, false),
            Node::Math(m) => self.math(&m.value, true),
            Node::Blockquote(_) => {
                self.open("blockquote", node, &[]);
                self.blocks(node);
                self.close("blockquote");
            }
            Node::List(l) => self.list(node, l),
            Node::ListItem(i) => self.list_item(node, i),
            Node::Link(l) => {
                let href = self.href(node, &l.url, false);
                let mut attrs = vec![("href", href)];
                if let Some(t) = &l.title {
                    attrs.push(("title", t.clone()));
                }
                self.open("a", node, &attrs);
                self.children(node);
                self.close("a");
            }
            Node::LinkReference(r) => self.link_reference(node, r),
            Node::Image(i) => {
                let src = self.href(node, &i.url, true);
                self.image(&src, &i.alt, i.title.as_deref());
            }
            Node::ImageReference(r) => self.image_reference(node, r),
            Node::Definition(_) | Node::FootnoteDefinition(_) | Node::Yaml(_) | Node::Toml(_) => {}
            Node::FootnoteReference(f) => self.footnote_reference(f),
            Node::Table(t) => self.table(node, t),
            Node::TableRow(_) | Node::TableCell(_) => self.children(node),
            Node::Html(h) => self.raw(&h.value),
            Node::MdxFlowExpression(e) => self.expression(node, &e.value, true),
            Node::MdxTextExpression(e) => self.expression(node, &e.value, false),
            Node::MdxjsEsm(_) => self.problem(node, "import and export are not allowed"),
            Node::MdxJsxFlowElement(_) | Node::MdxJsxTextElement(_) => self.jsx(node),
        }
    }

    fn wrap(&mut self, tag: &str, node: &'a Node) {
        self.raw(&format!("<{tag}>"));
        self.children(node);
        self.close(tag);
    }

    /// A container's block children, never tight.
    pub(crate) fn blocks(&mut self, node: &'a Node) {
        let was = self.tight;
        self.tight = false;
        self.children(node);
        self.tight = was;
    }

    pub(crate) fn image(&mut self, src: &str, alt: &str, title: Option<&str>) {
        let mut s = format!("<img src=\"{}\" alt=\"{}\"", escape(src), escape(alt));
        if let Some(t) = title {
            let _ = write!(s, " title=\"{}\"", escape(t));
        }
        s.push('>');
        self.raw(&s);
    }

    /// Without an ESM parser, markdown-rs reads `import x from "y"` as a
    /// paragraph. In MDX that line would run code, so it is refused here.
    fn refuse_esm(&mut self, root: &'a Node) {
        if self.flavour != Flavour::Mdx {
            return;
        }
        for c in root.children().into_iter().flatten() {
            if let Node::Paragraph(_) = c {
                let text = plain_text(c);
                if text.starts_with("import ") || text.starts_with("export ") {
                    self.problem(c, "import and export are not allowed");
                }
            }
        }
    }

    /// `{…}` in MDX: never run, shown as it was written.
    fn expression(&mut self, node: &Node, value: &str, flow: bool) {
        self.problem(
            node,
            "expressions in braces are not run; write \\{ for a brace",
        );
        if flow {
            self.raw("<p>");
        }
        self.text(&format!("{{{value}}}"));
        if flow {
            self.raw("</p>");
        }
    }

    fn footnote_section(&mut self) {
        if self.footnote_numbers.is_empty() {
            return;
        }
        let mut used: Vec<(usize, &'a mdast::FootnoteDefinition)> = self
            .footnotes
            .iter()
            .filter_map(|(id, f)| self.footnote_numbers.get(id).map(|n| (*n, *f)))
            .collect();
        used.sort_by_key(|(n, _)| *n);
        self.raw("<section class=\"footnotes\"><ol>");
        for (_, f) in used {
            let id = slug(&f.identifier);
            self.raw(&format!("<li id=\"fn-{id}\">"));
            let was = self.tight;
            self.tight = false;
            for c in &f.children {
                self.node(c);
            }
            self.tight = was;
            self.raw(&format!(
                " <a href=\"#fnref-{id}\" class=\"footnote-backref\">\u{21a9}</a></li>"
            ));
        }
        self.raw("</ol></section>");
    }
}

/// The headings as nested lists of links.
fn toc(headings: &[Heading]) -> String {
    let mut s = String::new();
    let mut open: Vec<u8> = Vec::new();
    for h in headings {
        while open.last().is_some_and(|l| *l > h.level) {
            s.push_str("</li></ol>");
            open.pop();
        }
        if open.last() == Some(&h.level) {
            s.push_str("</li>");
        } else {
            s.push_str("<ol>");
            open.push(h.level);
        }
        let _ = write!(
            s,
            "<li><a href=\"#{}\">{}</a>",
            escape(&h.id),
            escape(&h.text)
        );
    }
    for _ in open {
        s.push_str("</li></ol>");
    }
    s
}

/// Components that sit inside a line of text; the rest are blocks.
const INLINE: &[&str] = &[
    "Button",
    "Comment",
    "Date",
    "Embed",
    "Equation",
    "Mention",
    "PageNumber",
    "Ref",
];

/// A paragraph that holds nothing but block elements (`<Row>` lines in a
/// `<Table>`, a lone `<PageBreak />`): written without its `<p>`, which
/// would otherwise land around a table row or a section.
fn only_blocks(node: &Node) -> bool {
    let children = node.children().map(Vec::as_slice).unwrap_or_default();
    let mut any = false;
    for c in children {
        match c {
            Node::Text(t) if t.value.trim().is_empty() => {}
            Node::MdxJsxTextElement(e) => match e.name.as_deref() {
                Some(n) if INLINE.contains(&n) || n.starts_with(RESERVED) => return false,
                Some(n) if components::INTRINSIC.iter().any(|c| c.name == n) => return false,
                _ => any = true,
            },
            _ => return false,
        }
    }
    any
}

pub(crate) fn jsx_name(node: &Node) -> Option<&str> {
    match node {
        Node::MdxJsxFlowElement(e) => e.name.as_deref(),
        Node::MdxJsxTextElement(e) => e.name.as_deref(),
        _ => None,
    }
}

fn jsx_attributes(node: &Node) -> Option<&Vec<AttributeContent>> {
    match node {
        Node::MdxJsxFlowElement(e) => Some(&e.attributes),
        Node::MdxJsxTextElement(e) => Some(&e.attributes),
        _ => None,
    }
}
