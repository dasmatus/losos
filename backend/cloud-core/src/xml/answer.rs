//! The `<d:response>`s of a multistatus.

use super::{Markup, Name, Namespace};
use alloc::string::String;
use alloc::vec::Vec;

/// One `<d:response>` of a multistatus: the properties found, and the ones
/// asked for that are not there.
#[derive(losos_fields::Fields)]
#[fields(
    get(href, found, missing, other),
    set(found),
    edit(found, missing, other)
)]
pub struct Response {
    href: String,
    found: Vec<(Name, String)>,
    missing: Vec<Name>,
    /// Properties refused (PROPPATCH), with the status line to give.
    other: Vec<(Name, &'static str)>,
    /// A plain status instead of propstats.
    status: Option<&'static str>,
}

impl Response {
    #[must_use]
    pub fn new(href: String) -> Response {
        Response {
            href,
            found: Vec::new(),
            missing: Vec::new(),
            other: Vec::new(),
            status: None,
        }
    }

    /// A collection at `href`: its resource type, and nothing else yet.
    #[must_use]
    pub fn collection(href: String) -> Response {
        let mut response = Response::new(href);
        response.found.push((
            Namespace::Dav.name("resourcetype"),
            "<d:collection/>".into(),
        ));
        response
    }

    /// Something asked for at `href` that is not there.
    #[must_use]
    pub fn gone(href: String) -> Response {
        let mut response = Response::new(href);
        response.status = Some("404 Not Found");
        response
    }

    /// Put `name` with its value among the found, or among the missing.
    pub fn put(&mut self, name: Name, value: Option<String>) {
        match value {
            Some(value) => self.found.push((name, value)),
            None => self.missing.push(name),
        }
    }

    pub fn write(&self, out: &mut String) {
        out.push_str("<d:response><d:href>");
        out.push_str(&Markup::escape(&self.href));
        out.push_str("</d:href>");
        if let Some(status) = self.status {
            out.push_str("<d:status>HTTP/1.1 ");
            out.push_str(status);
            out.push_str("</d:status>");
        }
        if !self.found.is_empty() {
            out.push_str("<d:propstat><d:prop>");
            for (name, value) in &self.found {
                out.push_str(&Markup::wrap(name, value));
            }
            out.push_str("</d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat>");
        }
        if !self.missing.is_empty() {
            out.push_str("<d:propstat><d:prop>");
            for name in &self.missing {
                out.push_str(&Markup::wrap(name, ""));
            }
            out.push_str("</d:prop><d:status>HTTP/1.1 404 Not Found</d:status></d:propstat>");
        }
        let mut statuses: Vec<&str> = self.other.iter().map(|(_, status)| *status).collect();
        statuses.dedup();
        for status in statuses {
            out.push_str("<d:propstat><d:prop>");
            for (name, _) in self.other.iter().filter(|(_, other)| *other == status) {
                out.push_str(&Markup::wrap(name, ""));
            }
            out.push_str("</d:prop><d:status>HTTP/1.1 ");
            out.push_str(status);
            out.push_str("</d:status></d:propstat>");
        }
        out.push_str("</d:response>");
    }

    /// The whole answer, one response after another.
    #[must_use]
    pub fn multistatus(responses: &[Response]) -> String {
        let mut out = String::with_capacity(256 + responses.len() * 512);
        out.push_str(r#"<?xml version="1.0" encoding="utf-8"?>"#);
        out.push_str("\n<d:multistatus ");
        out.push_str(Namespace::declarations());
        out.push('>');
        for response in responses {
            response.write(&mut out);
        }
        out.push_str("</d:multistatus>");
        out
    }
}

#[cfg(test)]
mod tests;
