//! Address books and vCards in LosOS Cloud's `CardDAV` answers.

use alloc::{format, string::String, vec::Vec};

use super::entities::Entities;
use super::DavPath;

/// A multistatus LosOS Cloud wrote about contacts.
#[derive(Debug, Clone, Copy)]
pub struct CardAnswer;

impl CardAnswer {
    /// The address books in a PROPFIND answer for `user`'s `CardDAV` home:
    /// every `href` under it, not the home itself.
    #[must_use]
    pub fn books(xml: &str, user: &str) -> Vec<String> {
        let home = DavPath::books(user);
        xml.split("<d:response>")
            .filter(|response| response.contains("addressbook"))
            .flat_map(|response| Self::texts(response, "d:href"))
            .filter(|href| {
                href.starts_with(&home) && href.len() > home.len() && !href.contains("..")
            })
            .collect()
    }

    /// The vCards in an addressbook-query answer.
    #[must_use]
    pub fn cards(xml: &str) -> Vec<String> {
        Self::texts(xml, "card:address-data")
    }

    /// The text of every `<{tag}>`, entities undone. LosOS Cloud's own answer
    /// with its own prefixes (`cloud::xml::ROOT_NAMESPACES`), so a scan is
    /// enough.
    fn texts(xml: &str, tag: &str) -> Vec<String> {
        let open = format!("<{tag}>");
        let close = format!("</{tag}>");
        let mut out = Vec::new();
        let mut rest = xml;
        while let Some(at) = rest.find(&open) {
            let after = &rest[at + open.len()..];
            let Some(end) = after.find(&close) else { break };
            out.push(Entities::decode_lines(&after[..end]));
            rest = &after[end + close.len()..];
        }
        out
    }
}
