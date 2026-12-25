//! An element of a request's body, with its namespace already resolved,
//! which is all a `WebDAV` request needs.

use super::Name;
use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element {
    pub name: Name,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Element>,
    /// The text directly inside, concatenated.
    pub text: String,
    /// The element's own source, for dead properties stored as written.
    pub inner_xml: String,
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
mod tests {
    use super::*;

    #[test]
    fn only_the_five_entities_and_characters_resolve() {
        assert_eq!(Element::entity("amp").as_deref(), Some("&"));
        assert_eq!(Element::entity("#233").as_deref(), Some("é"));
        assert_eq!(Element::entity("#x41").as_deref(), Some("A"));
        assert_eq!(Element::entity("#xD800"), None);
        assert_eq!(Element::entity("nbsp"), None);
    }

    #[test]
    fn the_text_below_comes_in_order_and_trimmed() {
        let mut inner = Element::new(Name::new("DAV:", "b"));
        inner.text = " two ".into();
        let mut outer = Element::new(Name::new("DAV:", "a"));
        outer.text = " one ".into();
        outer.children.push(inner);
        assert_eq!(outer.deep_text(), "one two");
        assert!(outer.find(&[("DAV:", "b")]).is_some());
        assert!(outer.find(&[("DAV:", "b"), ("DAV:", "c")]).is_none());
    }
}
