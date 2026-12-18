//! One `WebDAV` write into LosOS Cloud over its socket, as nginx would send
//! it for the signed-in person: the request bytes and a short log line.

use crate::pins::dav_path;
use std::fmt::Write as _;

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
    /// The request's bytes, in the shape of [`crate::pins::request_bytes`].
    pub(crate) fn request(&self) -> String {
        let clean = |v: &str| v.chars().filter(|c| !c.is_control()).collect::<String>();
        let (head, user, body) = match self {
            DavWrite::Folder { user, path } => {
                (format!("MKCOL {}", dav_path(user, path)), user, "")
            }
            DavWrite::NewFile { user, path, body } => {
                let target = dav_path(user, path);
                (format!("PUT {}", target.trim_end_matches('/')), user, *body)
            }
        };
        let mut out = format!("{head} HTTP/1.1\r\nHost: localhost\r\n");
        let _ = write!(out, "X-Losos-Cloud-User: {}\r\n", clean(user));
        if matches!(self, DavWrite::NewFile { .. }) {
            out.push_str("If-None-Match: *\r\nContent-Type: text/markdown; charset=utf-8\r\n");
        }
        let _ = write!(out, "Content-Length: {}\r\n", body.len());
        let _ = write!(out, "User-Agent: {}\r\n", crate::pins::KEY_CLIENT);
        out.push_str("Connection: close\r\n\r\n");
        out.push_str(body);
        out
    }

    /// A short line for the fake backend's log of calls.
    pub(crate) fn describe(&self) -> String {
        match self {
            DavWrite::Folder { user, path } => format!("mkcol {user} {path}"),
            DavWrite::NewFile { user, path, .. } => format!("put {user} {path}"),
        }
    }
}
