//! What a row has, and what a query's words mean, as values to compare.

use crate::xml::{Name, Namespace};
use alloc::borrow::ToOwned;
use alloc::string::String;
use losos_convert::{Float, Unsigned};

/// Reads an HTTP date as seconds since the epoch.
pub type HttpDate = fn(&str) -> Option<u64>;

/// A file or folder, as a search sees it.
#[derive(Debug, Clone, Copy)]
pub struct Row<'a> {
    pub id: i64,
    pub name: &'a str,
    /// The folder it is in; the root is in none.
    pub parent: Option<&'a str>,
    pub mime: &'a str,
    pub dir: bool,
    pub size: u64,
    pub mtime: i64,
    pub favorite: bool,
}

/// A value a property has, for comparison.
#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum Value {
    Num(f64),
    Text(String),
}

impl Row<'_> {
    /// The value of the property `name`, when it is one files are sought by.
    #[must_use]
    pub fn value(&self, name: &Name) -> Option<Value> {
        Some(match name.known() {
            (Some(Namespace::Dav), "displayname") => Value::Text(self.name.to_owned()),
            (Some(Namespace::Dav), "getcontenttype") => Value::Text(if self.dir {
                "httpd/unix-directory".into()
            } else {
                self.mime.to_owned()
            }),
            (Some(Namespace::Dav), "getlastmodified")
            | (Some(Namespace::Nc), "upload_time" | "creation_time") => {
                Value::Num(self.mtime.float())
            }
            (Some(Namespace::Dav), "getcontentlength") | (Some(Namespace::Oc), "size") => {
                Value::Num(self.size.float())
            }
            (Some(Namespace::Oc), "fileid") => Value::Num(self.id.float()),
            (Some(Namespace::Oc), "favorite") => Value::Num(if self.favorite { 1.0 } else { 0.0 }),
            _ => return None,
        })
    }
}

impl Value {
    /// The query's word `text`, as the kind of value `name` has. A date is
    /// a number of seconds, an HTTP date or an RFC 3339 one.
    #[must_use]
    pub fn literal(name: &Name, text: &str, http_date: HttpDate) -> Value {
        let number = text.parse::<f64>().ok();
        let number = match name.known() {
            (Some(Namespace::Dav), "getlastmodified") => number.or_else(|| {
                http_date(text)
                    .or_else(|| {
                        chrono::DateTime::parse_from_rfc3339(text)
                            .ok()
                            .map(|date| date.timestamp().max(0).unsigned())
                    })
                    .map(Float::float)
            }),
            (Some(Namespace::Dav), "getcontentlength")
            | (Some(Namespace::Oc), "size" | "fileid" | "favorite")
            | (Some(Namespace::Nc), "upload_time" | "creation_time") => number,
            _ => None,
        };
        number.map_or_else(|| Value::Text(text.into()), Value::Num)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_is_read_as_its_property_wants_it() {
        let date = Namespace::Dav.name("getlastmodified");
        let http = |text: &str| (text == "Sun, 06 Nov 1994 08:49:37 GMT").then_some(784_111_777);
        let read = |name: &Name, text: &str| Value::literal(name, text, http);
        let moment = Value::Num(784_111_777.0);
        assert_eq!(read(&date, "784111777"), moment);
        assert_eq!(read(&date, "Sun, 06 Nov 1994 08:49:37 GMT"), moment);
        assert_eq!(read(&date, "1994-11-06T08:49:37Z"), moment);
        assert_eq!(read(&date, "1900-01-01T00:00:00Z"), Value::Num(0.0));
        assert_eq!(read(&date, "soon"), Value::Text("soon".into()));
        let name = Namespace::Dav.name("displayname");
        assert_eq!(read(&name, "2026"), Value::Text("2026".into()));
        let size = Namespace::Oc.name("size");
        assert_eq!(read(&size, "2026"), Value::Num(2026.0));
    }
}
