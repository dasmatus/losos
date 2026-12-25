//! Reads the XML bodies `WebDAV` clients send into `losos_cloud_core::xml`'s
//! tree. The bodies are a few hundred bytes, so a tree is simpler than a
//! stream. Doctypes are refused, so no entity is ever expanded beyond the
//! five XML defines and character references.

use crate::cloud::convert::Index;
use losos_cloud_core::xml::Namespace;
use quick_xml::events::Event;
use quick_xml::name::ResolveResult;
use quick_xml::NsReader;

pub use losos_cloud_core::xml::{Element, Name, PropChange, PropRequest, Response, XmlError};

pub const DAV: &str = Namespace::Dav.uri();
pub const OC: &str = Namespace::Oc.uri();
pub const NC: &str = Namespace::Nc.uri();
pub const SABRE: &str = Namespace::Sabre.uri();

/// Parse a document into its root element.
pub(crate) fn parse(body: &str) -> Result<Element, XmlError> {
    let mut reader = NsReader::from_str(body);
    let mut stack: Vec<(Element, usize)> = Vec::new();
    let mut root = None;
    loop {
        let start_pos = reader.buffer_position().index();
        let (res, ev) = reader
            .read_resolved_event()
            .map_err(|e| XmlError::Malformed(e.to_string()))?;
        let ns = match res {
            ResolveResult::Bound(ns) => AsRef::<str>::as_ref(&ns).to_owned(),
            _ => String::new(),
        };
        match ev {
            Event::Start(e) | Event::Empty(e) if root.is_some() => {
                let _ = e;
                return Err(XmlError::Malformed("content after the root".into()));
            }
            Event::Start(e) => {
                let el = element(&ns, &e)?;
                stack.push((el, reader.buffer_position().index()));
            }
            Event::Empty(e) => {
                let el = element(&ns, &e)?;
                match stack.last_mut() {
                    Some((parent, _)) => parent.children_mut().push(el),
                    None => root = Some(el),
                }
            }
            Event::End(_) => {
                let (mut el, inner_start) = stack
                    .pop()
                    .ok_or_else(|| XmlError::Malformed("unbalanced end tag".into()))?;
                body.get(inner_start..start_pos)
                    .unwrap_or_default()
                    .clone_into(el.inner_xml_mut());
                match stack.last_mut() {
                    Some((parent, _)) => parent.children_mut().push(el),
                    None => root = Some(el),
                }
            }
            Event::Text(t) => {
                if let Some((el, _)) = stack.last_mut() {
                    el.text_mut().push_str(&t.xml10_content());
                }
            }
            Event::CData(t) => {
                if let Some((el, _)) = stack.last_mut() {
                    el.text_mut().push_str(&t.xml10_content());
                }
            }
            Event::GeneralRef(r) => {
                let name = r.into_inner();
                let value = Element::entity(&name)
                    .ok_or_else(|| XmlError::Malformed(format!("unknown entity {name}")))?;
                if let Some((el, _)) = stack.last_mut() {
                    el.text_mut().push_str(&value);
                }
            }
            Event::DocType(_) => return Err(XmlError::Malformed("doctype".into())),
            Event::Eof => break,
            _ => {}
        }
    }
    if !stack.is_empty() {
        return Err(XmlError::Malformed("unclosed element".into()));
    }
    root.ok_or(XmlError::Empty)
}

fn element(ns: &str, e: &quick_xml::events::BytesStart<'_>) -> Result<Element, XmlError> {
    let local = AsRef::<str>::as_ref(&e.local_name()).to_owned();
    let mut attrs = Vec::new();
    for a in e.attributes() {
        let a = a.map_err(|e| XmlError::Malformed(e.to_string()))?;
        let key = AsRef::<str>::as_ref(&a.key.local_name()).to_owned();
        let value = a
            .normalized_value(quick_xml::XmlVersion::Implicit1_0)
            .map_err(|e| XmlError::Malformed(e.to_string()))?
            .into_owned();
        attrs.push((key, value));
    }
    let mut el = Element::new(Name::new(ns, &local));
    el.set_attrs(attrs);
    Ok(el)
}

pub(crate) fn multistatus(responses: &[Response]) -> String {
    Response::multistatus(responses)
}

/// A Sabre-style error body, which the clients show the message of.
pub(crate) fn error(exception: &str, message: &str) -> String {
    losos_cloud_core::xml::Markup::error(exception, message)
}

pub(crate) fn parse_propfind(body: &str) -> Result<PropRequest, XmlError> {
    if body.trim().is_empty() {
        return Ok(PropRequest::everything());
    }
    PropRequest::read(&parse(body)?)
}

pub(crate) fn parse_proppatch(body: &str) -> Result<Vec<PropChange>, XmlError> {
    PropChange::read(&parse(body)?)
}

#[cfg(test)]
mod tests;
