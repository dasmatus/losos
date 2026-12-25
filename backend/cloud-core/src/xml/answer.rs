//! The `<d:response>`s of a multistatus.

use super::{Markup, Name, Namespace};
use alloc::string::String;
use alloc::vec::Vec;

/// One `<d:response>` of a multistatus: the properties found, and the ones
/// asked for that are not there.
pub struct Response {
    pub href: String,
    pub found: Vec<(Name, String)>,
    pub missing: Vec<Name>,
    /// Properties refused (PROPPATCH), with the status line to give.
    pub other: Vec<(Name, &'static str)>,
    /// A plain status instead of propstats.
    pub status: Option<&'static str>,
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
mod tests {
    use super::*;

    #[test]
    fn multistatus_writes_found_and_missing() {
        let mut response = Response::new("/remote.php/dav/files/a/x y".into());
        response.put(Namespace::Dav.name("getetag"), Some("&quot;1&quot;".into()));
        response.put(Name::new("urn:x", "odd"), None);
        let out = Response::multistatus(&[response]);
        assert!(out.contains("<d:href>/remote.php/dav/files/a/x y</d:href>"));
        assert!(out.contains("<d:getetag>&quot;1&quot;</d:getetag>"));
        assert!(out.contains(r#"<x:odd xmlns:x="urn:x"/>"#));
        assert!(out.contains("404 Not Found"));
    }

    #[test]
    fn a_plain_status_stands_alone() {
        let mut out = String::new();
        Response::gone("/a&b".into()).write(&mut out);
        assert_eq!(
            out,
            "<d:response><d:href>/a&amp;b</d:href><d:status>HTTP/1.1 404 Not Found</d:status></d:response>"
        );
    }
}
