//! An OCS answer: its status and message around the data. v1 always
//! answers 200 with the outcome in `statuscode`, v2 with the real HTTP
//! status; XML unless the client asks for JSON.

use crate::xml::Markup;
use alloc::string::String;
use core::fmt::Write;
use serde_json::{json, Value};

/// How one request wants its OCS answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Envelope {
    pub v2: bool,
    pub json: bool,
}

impl Envelope {
    #[must_use]
    pub fn of(path: &str, query: &str, accept: Option<&str>) -> Envelope {
        Envelope {
            v2: path.starts_with("/ocs/v2.php"),
            json: query.split('&').any(|part| part == "format=json")
                || accept.is_some_and(|accept| accept.contains("application/json")),
        }
    }

    /// The HTTP status an answer with this outcome goes out with.
    #[must_use]
    pub fn http(self, status: u16) -> u16 {
        if self.v2 {
            status
        } else {
            200
        }
    }

    fn code(self, status: u16) -> u16 {
        if self.v2 {
            return status;
        }
        // OCS v1's own codes: 997 unauthorised, 998 not found, 996 error.
        match status {
            200..=299 => 100,
            401 => 997,
            404 => 998,
            403 => 403,
            400 => 400,
            _ => 996,
        }
    }

    fn meta(self, status: u16, message: &str) -> Value {
        let fine = (200..300).contains(&status);
        let message = if message.is_empty() && fine {
            "OK"
        } else {
            message
        };
        json!({
            "status": if fine { "ok" } else { "failure" },
            "statuscode": self.code(status),
            "message": message,
        })
    }

    /// The answer as JSON.
    #[must_use]
    pub fn document(self, status: u16, message: &str, data: &Value) -> Value {
        json!({ "ocs": { "meta": self.meta(status, message), "data": data } })
    }

    /// The answer as XML.
    #[must_use]
    pub fn markup(self, status: u16, message: &str, data: &Value) -> String {
        let mut out = String::from(r#"<?xml version="1.0"?>"#);
        out.push_str("\n<ocs>");
        Self::write("meta", &self.meta(status, message), &mut out);
        Self::write("data", data, &mut out);
        out.push_str("</ocs>\n");
        out
    }

    /// OCS's XML form of a JSON value: objects become elements, list items
    /// `<element>`.
    fn write(name: &str, value: &Value, out: &mut String) {
        let is_tag = name.starts_with(|first: char| first.is_ascii_alphabetic())
            && name
                .chars()
                .all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '_' | '-'));
        let tag = if is_tag { name } else { "element" };
        if value.is_null() {
            let _ = write!(out, "<{tag}/>");
            return;
        }
        let _ = write!(out, "<{tag}>");
        match value {
            Value::Null => {}
            Value::Object(map) => {
                for (key, inner) in map {
                    Self::write(key, inner, out);
                }
            }
            Value::Array(items) => {
                for inner in items {
                    Self::write("element", inner, out);
                }
            }
            Value::Bool(yes) => out.push(if *yes { '1' } else { '0' }),
            Value::Number(number) => {
                let _ = write!(out, "{number}");
            }
            Value::String(text) => out.push_str(&Markup::escape(text)),
        }
        let _ = write!(out, "</{tag}>");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ocs_xml_turns_lists_into_elements() {
        let mut out = String::new();
        Envelope::write(
            "data",
            &json!({"a": [1, 2], "b": true, "c": "x<y"}),
            &mut out,
        );
        assert_eq!(
            out,
            "<data><a><element>1</element><element>2</element></a><b>1</b><c>x&lt;y</c></data>"
        );
        out.clear();
        Envelope::write("1st", &json!({"": null, "n": false}), &mut out);
        assert_eq!(out, "<element><element/><n>0</n></element>");
    }

    #[test]
    fn the_first_version_hides_the_status_in_its_own_code() {
        let old = Envelope::of("/ocs/v1.php/cloud/user", "", None);
        let new = Envelope::of("/ocs/v2.php/cloud/user", "a=b&format=json", None);
        assert!(!old.json && new.json);
        assert!(Envelope::of("/", "", Some("application/json")).json);
        assert_eq!((old.http(404), new.http(404)), (200, 404));
        let code = |envelope: Envelope, status| {
            envelope.document(status, "", &Value::Null)["ocs"]["meta"]["statuscode"].clone()
        };
        assert_eq!(code(old, 200), 100);
        assert_eq!(code(old, 401), 997);
        assert_eq!(code(old, 500), 996);
        assert_eq!(code(new, 200), 200);
        let failed = old.document(404, "gone", &Value::Null);
        assert_eq!(failed["ocs"]["meta"]["status"], "failure");
        assert_eq!(failed["ocs"]["meta"]["message"], "gone");
        assert!(old
            .markup(200, "", &json!([]))
            .ends_with("<message>OK</message></meta><data></data></ocs>\n"));
    }
}
