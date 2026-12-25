//! What a PROPFIND asks for and what a PROPPATCH changes.

use super::{Element, Name, Namespace, XmlError};
use alloc::vec::Vec;

/// What a PROPFIND asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PropRequest {
    AllProp(Vec<Name>),
    PropName,
    Props(Vec<Name>),
}

impl PropRequest {
    /// What an empty body asks for.
    #[must_use]
    pub fn everything() -> PropRequest {
        PropRequest::AllProp(Vec::new())
    }

    /// The request in a PROPFIND's root element.
    ///
    /// # Errors
    /// When the root is not a `propfind`.
    pub fn read(root: &Element) -> Result<PropRequest, XmlError> {
        let dav = Namespace::Dav.uri();
        if !root.is(dav, "propfind") {
            return Err(XmlError::Malformed("not a propfind".into()));
        }
        if root.child(dav, "propname").is_some() {
            return Ok(PropRequest::PropName);
        }
        if root.child(dav, "allprop").is_some() {
            let include = root.child(dav, "include").map_or_default(Element::names);
            return Ok(PropRequest::AllProp(include));
        }
        Ok(root
            .child(dav, "prop")
            .map_or_else(Self::everything, |prop| PropRequest::Props(prop.names())))
    }

    /// The properties asked for by name, or `usual` when none were.
    #[must_use]
    pub fn names_or(&self, usual: &[(Namespace, &str)]) -> Vec<Name> {
        match self {
            PropRequest::Props(names) => names.clone(),
            _ => usual.iter().map(|(ns, local)| ns.name(local)).collect(),
        }
    }
}

/// One change of a PROPPATCH, in document order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PropChange {
    Set(Element),
    Remove(Name),
}

impl PropChange {
    /// The changes in a PROPPATCH's root element.
    ///
    /// # Errors
    /// When the root is not a `propertyupdate`.
    pub fn read(root: &Element) -> Result<Vec<PropChange>, XmlError> {
        let dav = Namespace::Dav.uri();
        if !root.is(dav, "propertyupdate") {
            return Err(XmlError::Malformed("not a propertyupdate".into()));
        }
        let mut out = Vec::new();
        for operation in &root.children {
            let set = operation.is(dav, "set");
            if !set && !operation.is(dav, "remove") {
                continue;
            }
            for prop in operation.children_named(dav, "prop") {
                for changed in &prop.children {
                    out.push(if set {
                        PropChange::Set(changed.clone())
                    } else {
                        PropChange::Remove(changed.name.clone())
                    });
                }
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_of_another_kind_is_refused() {
        let root = Element::new(Namespace::Dav.name("lockinfo"));
        let asked = PropRequest::read(&root).unwrap_err();
        assert_eq!(
            std::string::ToString::to_string(&asked),
            "malformed XML: not a propfind"
        );
        assert!(PropChange::read(&root).is_err());
    }

    #[test]
    fn changes_keep_their_order() {
        let dav = Namespace::Dav;
        let group = |kind: &str, local: &str| {
            let mut prop = Element::new(dav.name("prop"));
            prop.children.push(Element::new(Namespace::Oc.name(local)));
            let mut operation = Element::new(dav.name(kind));
            operation.children.push(prop);
            operation
        };
        let mut root = Element::new(dav.name("propertyupdate"));
        root.children = std::vec![
            group("remove", "tags"),
            group("other", "size"),
            group("set", "favorite")
        ];
        let changes = PropChange::read(&root).unwrap();
        assert_eq!(changes.len(), 2);
        assert_eq!(changes[0], PropChange::Remove(Namespace::Oc.name("tags")));
        assert!(matches!(&changes[1], PropChange::Set(el) if el.name.local == "favorite"));
    }
}
