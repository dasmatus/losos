//! A folder of LosOS Cloud, read off its `WebDAV` multistatus.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};

use serde::Serialize;

use super::entities::Entities;
use super::DavPath;

/// One row of a folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get)]
pub struct Entry {
    name: String,
    /// From the top of LosOS Cloud, `/Documents/plan.pdf`.
    path: String,
    id: u64,
    folder: bool,
    size: Option<u64>,
}

impl Entry {
    /// Read a multistatus for the folder at `path`: every entry but the
    /// folder itself, folders first, then by name.
    #[must_use]
    pub fn read(xml: &str, user: &str, path: &str) -> Vec<Entry> {
        let marker = format!("/remote.php/dav/files/{user}/");
        let own = path.trim_matches('/');
        let mut rows: Vec<Entry> = Self::elements(xml, "response")
            .into_iter()
            .filter_map(|response| Self::row(response, &marker, own))
            .collect();
        rows.sort_by(|left, right| {
            right
                .folder
                .cmp(&left.folder)
                .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
        });
        rows
    }

    fn row(response: &str, marker: &str, own: &str) -> Option<Entry> {
        let href = Self::elements(response, "href").first()?.trim();
        let href = DavPath::decode(&Entities::decode(href));
        let at = href.find(marker)?;
        let inner = href[at + marker.len()..].trim_matches('/');
        if inner == own {
            return None;
        }
        let id = Self::number(response, "fileid")?;
        let folder = Self::elements(response, "resourcetype")
            .first()
            .is_some_and(|kind| !Self::elements(kind, "collection").is_empty());
        let name = inner.rsplit('/').next().unwrap_or(inner);
        if name.is_empty() {
            return None;
        }
        Some(Entry {
            name: name.to_string(),
            path: format!("/{inner}"),
            id,
            folder,
            size: Self::number(response, "size"),
        })
    }

    /// The first element named `local` that holds a number.
    fn number(xml: &str, local: &str) -> Option<u64> {
        Self::elements(xml, local)
            .into_iter()
            .find_map(|text| text.trim().parse().ok())
    }

    /// The inner text of every element named `local` (any namespace prefix).
    fn elements<'a>(xml: &'a str, local: &str) -> Vec<&'a str> {
        let mut out = Vec::new();
        let mut rest = xml;
        while let Some(start) = rest.find('<') {
            rest = &rest[start + 1..];
            let Some(close) = rest.find('>') else { break };
            let tag = &rest[..close];
            let name = tag
                .split(|letter: char| letter.is_whitespace() || letter == '/')
                .next()
                .unwrap_or("");
            let bare = name.rsplit(':').next().unwrap_or("");
            if tag.starts_with('/') || bare != local {
                continue;
            }
            let after = &rest[close + 1..];
            if tag.ends_with('/') {
                out.push("");
                rest = after;
                continue;
            }
            let end_tag = format!("</{name}>");
            let Some(end) = after.find(&end_tag) else {
                break;
            };
            out.push(&after[..end]);
            rest = &after[end + end_tag.len()..];
        }
        out
    }
}
