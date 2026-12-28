//! What a request asks of a file's earlier versions, and what is said of
//! each.

use crate::util::Stamp;
use crate::xml::{Markup, Namespace, PropRequest, Response};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// One request to the versions. A file and a version go by number; `None`
/// is a name that is not one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionAsk {
    /// The versions of a file.
    List(Option<i64>),
    /// A folder above them.
    Folder,
    /// The version of a file from a moment.
    Download(Option<(i64, i64)>),
    Restore(Option<(i64, i64)>),
    Options,
    Refused,
}

impl VersionAsk {
    #[must_use]
    pub fn of(method: &str, rest: &str) -> VersionAsk {
        let parts: Vec<&str> = rest.split('/').filter(|part| !part.is_empty()).collect();
        let version = |id: &str, mtime: &str| Some((id.parse().ok()?, mtime.parse().ok()?));
        match (method, parts.as_slice()) {
            ("PROPFIND", ["versions", id]) => VersionAsk::List(id.parse().ok()),
            ("GET" | "HEAD", ["versions", id, mtime]) => VersionAsk::Download(version(id, mtime)),
            ("MOVE", ["versions", id, mtime]) => VersionAsk::Restore(version(id, mtime)),
            ("PROPFIND", _) => VersionAsk::Folder,
            ("OPTIONS", _) => VersionAsk::Options,
            _ => VersionAsk::Refused,
        }
    }
}

/// An earlier content of a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(build)]
pub struct Earlier {
    file: i64,
    /// The mtime the content had, which is also its name.
    mtime: i64,
    size: u64,
}

impl Earlier {
    #[must_use]
    pub fn response(&self, base: &str, request: &PropRequest) -> Response {
        let Earlier { file, mtime, size } = *self;
        let mut response = Response::new(format!("{base}/versions/{file}/{mtime}"));
        let names = request.names_or(&[
            (Namespace::Dav, "getcontentlength"),
            (Namespace::Dav, "getlastmodified"),
            (Namespace::Dav, "getetag"),
        ]);
        for name in names {
            let value = match name.known() {
                (Some(Namespace::Dav), "getcontentlength") => Some(size.to_string()),
                (Some(Namespace::Dav), "getlastmodified") => Some(Stamp::new(mtime).http()),
                (Some(Namespace::Dav), "getetag") => {
                    Some(Markup::escape(&format!("\"v{file}-{mtime}\"")))
                }
                (Some(Namespace::Nc), "has-preview") => Some("false".into()),
                (Some(Namespace::Dav), "resourcetype") | (Some(Namespace::Nc), "version-label") => {
                    Some(String::new())
                }
                _ => None,
            };
            response.put(name, value);
        }
        response
    }
}

#[cfg(test)]
mod tests;
