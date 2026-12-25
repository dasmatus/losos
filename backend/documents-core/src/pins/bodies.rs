//! The bodies of the requests: XML for `WebDAV` and `CardDAV`, JSON for
//! GraphQL.

use alloc::{
    format,
    string::{String, ToString},
};
use serde_json::json;

use super::entities::Entities;
use super::PinLimit;

/// The bodies that never change.
#[derive(Debug, Clone, Copy)]
pub(super) enum Body {
    /// What a folder's rows need.
    Folder,
    /// Which address books there are.
    Books,
    /// Every card of one address book.
    Cards,
}

impl Body {
    pub(super) fn text(self) -> &'static str {
        match self {
            Body::Folder => concat!(
                r#"<?xml version="1.0"?>"#,
                r#"<d:propfind xmlns:d="DAV:" xmlns:oc="http://owncloud.org/ns">"#,
                "<d:prop><d:resourcetype/><oc:fileid/><oc:size/></d:prop>",
                "</d:propfind>",
            ),
            Body::Books => concat!(
                r#"<?xml version="1.0"?>"#,
                r#"<d:propfind xmlns:d="DAV:"><d:prop><d:resourcetype/></d:prop></d:propfind>"#,
            ),
            Body::Cards => concat!(
                r#"<?xml version="1.0"?>"#,
                r#"<card:addressbook-query xmlns:d="DAV:" xmlns:card="urn:ietf:params:xml:ns:carddav">"#,
                "<d:prop><card:address-data/></d:prop>",
                "</card:addressbook-query>",
            ),
        }
    }

    /// A `WebDAV` SEARCH (RFC 5323, as LosOS Cloud speaks it) for names that
    /// hold `query`, anywhere under the owner's files. `%` is the wildcard,
    /// so one typed in the text is dropped rather than matched as one.
    pub(super) fn search(user: &str, query: &str) -> String {
        format!(
            concat!(
                r#"<?xml version="1.0" encoding="UTF-8"?>"#,
                r#"<d:searchrequest xmlns:d="DAV:" xmlns:oc="http://owncloud.org/ns">"#,
                "<d:basicsearch>",
                "<d:select><d:prop><d:resourcetype/><oc:fileid/><oc:size/></d:prop></d:select>",
                "<d:from><d:scope><d:href>{scope}</d:href><d:depth>infinity</d:depth></d:scope></d:from>",
                "<d:where><d:like><d:prop><d:displayname/></d:prop><d:literal>%{literal}%</d:literal></d:like></d:where>",
                "<d:orderby/>",
                "<d:limit><d:nresults>{limit}</d:nresults></d:limit>",
                "</d:basicsearch>",
                "</d:searchrequest>",
            ),
            scope = Entities::escape(&format!("/files/{user}")),
            literal = Entities::escape(&query.replace('%', "")),
            limit = PinLimit::Hits.size(),
        )
    }

    /// The GraphQL request for a person's contacts that match `query`: the
    /// field `contactMatches` (`backend/graphql-cloud/contacts.graphql`).
    pub(super) fn contacts(query: &str, want: &str) -> String {
        let document = "query ($q: String!, $want: String) { \
            contactMatches(q: $q, want: $want) { knownMatrixIds matches { \
            rank key source name picture emails matrixId meshAddress contactId } } }";
        json!({ "query": document, "variables": { "q": query, "want": want } }).to_string()
    }
}
