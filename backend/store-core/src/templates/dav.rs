//! One `WebDAV` write into LosOS Cloud, as nginx would send it for the
//! signed-in person: the request's text and a short log line.

use alloc::{format, string::String};
use core::fmt::Write as _;

/// One `WebDAV` write into LosOS Cloud.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DavWrite<'a> {
    /// `MKCOL`: make one folder.
    Folder { user: &'a str, path: &'a str },
    /// `PUT` of a file that must not exist yet.
    NewFile {
        user: &'a str,
        path: &'a str,
        body: &'a str,
    },
}

impl DavWrite<'_> {
    /// The request's text, in the shape of lososd's other requests to LosOS
    /// Cloud: `target` encodes a person's folder as an address that ends in
    /// `/`, and `client` is the name lososd goes by.
    #[must_use]
    pub fn request(&self, target: fn(&str, &str) -> String, client: &str) -> String {
        let (head, user, body) = match *self {
            DavWrite::Folder { user, path } => (format!("MKCOL {}", target(user, path)), user, ""),
            DavWrite::NewFile { user, path, body } => {
                let folder = target(user, path);
                (format!("PUT {}", folder.trim_end_matches('/')), user, body)
            }
        };
        let person: String = user.chars().filter(|part| !part.is_control()).collect();
        let mut out = format!("{head} HTTP/1.1\r\nHost: localhost\r\n");
        let _ = write!(out, "X-Losos-Cloud-User: {person}\r\n");
        if matches!(self, DavWrite::NewFile { .. }) {
            out.push_str("If-None-Match: *\r\nContent-Type: text/markdown; charset=utf-8\r\n");
        }
        let _ = write!(out, "Content-Length: {}\r\n", body.len());
        let _ = write!(out, "User-Agent: {client}\r\n");
        out.push_str("Connection: close\r\n\r\n");
        out.push_str(body);
        out
    }

    /// A short line for a log of calls.
    #[must_use]
    pub fn describe(&self) -> String {
        match self {
            DavWrite::Folder { user, path } => format!("mkcol {user} {path}"),
            DavWrite::NewFile { user, path, .. } => format!("put {user} {path}"),
        }
    }
}
