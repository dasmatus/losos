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
        for operation in root.children() {
            let set = operation.is(dav, "set");
            if !set && !operation.is(dav, "remove") {
                continue;
            }
            for prop in operation.children_named(dav, "prop") {
                for changed in prop.children() {
                    out.push(if set {
                        PropChange::Set(changed.clone())
                    } else {
                        PropChange::Remove(changed.name().clone())
                    });
                }
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests;
