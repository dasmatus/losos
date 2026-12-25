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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Earlier {
    pub file: i64,
    /// The mtime the content had, which is also its name.
    pub mtime: i64,
    pub size: u64,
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
                (Some(Namespace::Dav), "getlastmodified") => Some(Stamp(mtime).http()),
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
mod tests {
    use super::*;

    #[test]
    fn a_version_is_a_file_and_a_moment() {
        let ask = VersionAsk::of;
        assert_eq!(ask("PROPFIND", "versions/7"), VersionAsk::List(Some(7)));
        assert_eq!(ask("PROPFIND", "versions/x"), VersionAsk::List(None));
        assert_eq!(ask("PROPFIND", ""), VersionAsk::Folder);
        assert_eq!(
            ask("GET", "/versions/7/99/"),
            VersionAsk::Download(Some((7, 99)))
        );
        assert_eq!(ask("MOVE", "versions/7/x"), VersionAsk::Restore(None));
        assert_eq!(ask("DELETE", "versions/7/99"), VersionAsk::Refused);
    }

    #[test]
    fn a_version_answers_what_it_knows() {
        let version = Earlier {
            file: 7,
            mtime: 0,
            size: 5,
        };
        let all = version.response("/v/eva", &PropRequest::everything());
        assert_eq!(all.href, "/v/eva/versions/7/0");
        assert_eq!(all.found[2].1, "&quot;v7-0&quot;");
        let odd = Namespace::Oc.name("tags");
        let asked = version.response("/v/eva", &PropRequest::Props(std::vec![odd.clone()]));
        assert_eq!(asked.missing, [odd]);
    }
}
