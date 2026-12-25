//! What a request asks of the trash bin, and what it says of an item.

use crate::util::{Href, Stamp};
use crate::xml::{Markup, Name, Namespace, PropRequest, Response};
use alloc::format;
use alloc::string::{String, ToString};

/// One request to the trash bin; an item goes by its stored name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrashAsk<'a> {
    List(TrashList<'a>),
    Download(&'a str),
    Restore(&'a str),
    /// Delete everything for good.
    Empty,
    /// Delete one item for good.
    Purge(&'a str),
    Options,
    Refused,
}

/// Which part of the bin a PROPFIND lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrashList<'a> {
    /// The bin's two areas.
    Areas,
    /// The items.
    Items,
    Item(&'a str),
    /// The area an item is moved into to be restored.
    Restore,
    Nowhere,
}

impl<'a> TrashAsk<'a> {
    #[must_use]
    pub fn of(method: &str, rest: &'a str) -> TrashAsk<'a> {
        let (area, item) = rest.split_once('/').unwrap_or((rest, ""));
        let whole = item.is_empty();
        let single = !whole && !item.contains('/');
        match (method, area) {
            ("PROPFIND", _) => TrashAsk::List(TrashList::of(area, item)),
            ("GET" | "HEAD", "trash") if single => TrashAsk::Download(item),
            ("MOVE", "trash") if single => TrashAsk::Restore(item),
            ("DELETE", "trash") if whole => TrashAsk::Empty,
            ("DELETE", "trash") if single => TrashAsk::Purge(item),
            ("OPTIONS", _) => TrashAsk::Options,
            _ => TrashAsk::Refused,
        }
    }
}

impl<'a> TrashList<'a> {
    fn of(area: &str, item: &'a str) -> TrashList<'a> {
        match (area, item) {
            ("", _) => TrashList::Areas,
            ("trash", "") => TrashList::Items,
            ("trash", stored) => TrashList::Item(stored),
            ("restore", _) => TrashList::Restore,
            _ => TrashList::Nowhere,
        }
    }
}

/// A file or folder in the trash bin.
#[derive(Debug, Clone, Copy)]
pub struct Discarded<'a> {
    pub id: i64,
    /// Where it was, relative to the owner's root.
    pub original: &'a str,
    pub name: &'a str,
    pub mime: &'a str,
    pub dir: bool,
    pub size: u64,
    pub deleted: i64,
    /// Its name in the bin.
    pub stored: &'a str,
}

impl Discarded<'_> {
    /// The item in the bin at `base`.
    #[must_use]
    pub fn response(&self, base: &str, request: &PropRequest) -> Response {
        let end = if self.dir { "/" } else { "" };
        let mut response =
            Response::new(format!("{base}/trash/{}{end}", Href::encode(self.stored)));
        let names = request.names_or(&[
            (Namespace::Dav, "resourcetype"),
            (Namespace::Dav, "getcontentlength"),
            (Namespace::Dav, "getlastmodified"),
            (Namespace::Nc, "trashbin-filename"),
            (Namespace::Nc, "trashbin-original-location"),
            (Namespace::Nc, "trashbin-deletion-time"),
        ]);
        for name in names {
            let value = self.value(&name);
            response.put(name, value);
        }
        response
    }

    fn value(&self, name: &Name) -> Option<String> {
        match name.known() {
            (Some(Namespace::Dav), "resourcetype") => Some(if self.dir {
                "<d:collection/>".into()
            } else {
                String::new()
            }),
            (Some(Namespace::Dav), "getcontentlength") if !self.dir => Some(self.size.to_string()),
            (Some(Namespace::Dav), "getcontenttype") if !self.dir => {
                Some(Markup::escape(self.mime))
            }
            (Some(Namespace::Dav), "getlastmodified") => Some(Stamp(self.deleted).http()),
            (Some(Namespace::Dav), "getetag") => Some(Markup::escape(&format!("\"t{}\"", self.id))),
            (Some(Namespace::Dav), "displayname") | (Some(Namespace::Nc), "trashbin-filename") => {
                Some(Markup::escape(self.name))
            }
            (Some(Namespace::Oc), "size") => Some(self.size.to_string()),
            (Some(Namespace::Oc), "fileid" | "id") => Some(self.id.to_string()),
            (Some(Namespace::Oc), "permissions") => Some("GD".into()),
            (Some(Namespace::Nc), "trashbin-original-location") => {
                Some(Markup::escape(self.original))
            }
            (Some(Namespace::Nc), "trashbin-deletion-time") => Some(self.deleted.to_string()),
            (Some(Namespace::Nc), "has-preview") => Some("false".into()),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_names_an_item_by_one_name() {
        let ask = TrashAsk::of;
        assert_eq!(ask("GET", "trash/a.d1"), TrashAsk::Download("a.d1"));
        assert_eq!(ask("GET", "trash"), TrashAsk::Refused);
        assert_eq!(ask("MOVE", "trash/a/b"), TrashAsk::Refused);
        assert_eq!(ask("DELETE", "trash"), TrashAsk::Empty);
        assert_eq!(ask("DELETE", "trash/a"), TrashAsk::Purge("a"));
        assert_eq!(ask("DELETE", "trash/a/b"), TrashAsk::Refused);
        assert_eq!(ask("PROPFIND", ""), TrashAsk::List(TrashList::Areas));
        assert_eq!(ask("PROPFIND", "trash"), TrashAsk::List(TrashList::Items));
        assert_eq!(ask("PROPFIND", "x"), TrashAsk::List(TrashList::Nowhere));
    }

    #[test]
    fn a_folder_has_no_length_to_give() {
        let folder = Discarded {
            id: 4,
            original: "Docs/a&b",
            name: "a&b",
            mime: "application/octet-stream",
            dir: true,
            size: 9,
            deleted: 0,
            stored: "a&b.d1",
        };
        let all = folder.response("/t/eva", &PropRequest::everything());
        assert_eq!(all.href, "/t/eva/trash/a%26b.d1/");
        assert_eq!(all.found.len(), 5);
        assert_eq!(all.missing, [Namespace::Dav.name("getcontentlength")]);
        let etag = PropRequest::Props(std::vec![Namespace::Dav.name("getetag")]);
        let asked = folder.response("/t/eva", &etag);
        assert_eq!(asked.found[0].1, "&quot;t4&quot;");
    }
}
