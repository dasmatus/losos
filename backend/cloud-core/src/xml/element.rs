//! An element of a request's body, with its namespace already resolved,
//! which is all a `WebDAV` request needs.

use super::Name;
use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(
    get(name, children, text, inner_xml),
    set(attrs, children, text),
    edit(children, text, inner_xml),
    take(name)
)]
pub struct Element {
    name: Name,
    attrs: Vec<(String, String)>,
    children: Vec<Element>,
    /// The text directly inside, concatenated.
    text: String,
    /// The element's own source, for dead properties stored as written.
    inner_xml: String,
}

impl Element {
    /// An empty element.
    #[must_use]
    pub fn new(name: Name) -> Element {
        Element {
            name,
            attrs: Vec::new(),
            children: Vec::new(),
            text: String::new(),
            inner_xml: String::new(),
        }
    }

    #[must_use]
    pub fn is(&self, ns: &str, local: &str) -> bool {
        self.name.is(ns, local)
    }

    #[must_use]
    pub fn child(&self, ns: &str, local: &str) -> Option<&Element> {
        self.children.iter().find(|child| child.is(ns, local))
    }

    pub fn children_named<'a>(
        &'a self,
        ns: &'a str,
        local: &'a str,
    ) -> impl Iterator<Item = &'a Element> + 'a {
        self.children
            .iter()
            .filter(move |child| child.is(ns, local))
    }

    /// The first element at this path of children.
    #[must_use]
    pub fn find(&self, path: &[(&str, &str)]) -> Option<&Element> {
        let mut current = self;
        for (ns, local) in path {
            current = current.child(ns, local)?;
        }
        Some(current)
    }

    /// The names of the elements directly inside.
    #[must_use]
    pub fn names(&self) -> Vec<Name> {
        self.children
            .iter()
            .map(|child| child.name.clone())
            .collect()
    }

    /// The attribute of this name, whatever its namespace.
    #[must_use]
    pub fn attr(&self, key: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.as_str())
    }

    /// All text below, trimmed.
    #[must_use]
    pub fn deep_text(&self) -> String {
        let mut text = self.text.clone();
        for child in &self.children {
            text.push_str(&child.deep_text());
        }
        text.trim().to_owned()
    }

    /// What `&name;` stands for: the five entities XML defines and
    /// character references, and no other.
    #[must_use]
    pub fn entity(name: &str) -> Option<String> {
        match name {
            "amp" => Some("&".into()),
            "lt" => Some("<".into()),
            "gt" => Some(">".into()),
            "quot" => Some("\"".into()),
            "apos" => Some("'".into()),
            hex if hex.starts_with("#x") => u32::from_str_radix(&hex[2..], 16)
                .ok()
                .and_then(char::from_u32)
                .map(String::from),
            decimal if decimal.starts_with('#') => decimal[1..]
                .parse()
                .ok()
                .and_then(char::from_u32)
                .map(String::from),
            _ => None,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum XmlError {
    #[error("malformed XML: {0}")]
    Malformed(String),
    #[error("no root element")]
    Empty,
}

#[cfg(test)]
mod tests;
