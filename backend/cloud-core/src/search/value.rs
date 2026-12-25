//! What a row has, and what a query's words mean, as values to compare.

use crate::xml::{Name, Namespace};
use alloc::borrow::ToOwned;
use alloc::string::String;
use losos_convert::{Float, Unsigned};

/// Reads an HTTP date as seconds since the epoch.
pub type HttpDate = fn(&str) -> Option<u64>;

/// A file or folder, as a search sees it.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(get(name, parent, dir), set(parent), build)]
pub struct Row<'a> {
    id: i64,
    name: &'a str,
    /// The folder it is in; the root is in none.
    parent: Option<&'a str>,
    mime: &'a str,
    dir: bool,
    size: u64,
    mtime: i64,
    favorite: bool,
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
mod tests;
