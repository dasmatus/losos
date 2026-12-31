//! One catalogue entry and the lists the pages read.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use serde::{Deserialize, Serialize};

/// What kind of thing a store entry is. Mirrors the UI's `StoreKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StoreKind {
    Mcp,
    Service,
    Skill,
    Config,
    Template,
}

impl StoreKind {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mcp => "mcp",
            Self::Service => "service",
            Self::Skill => "skill",
            Self::Config => "config",
            Self::Template => "template",
        }
    }
}

/// One entry of a catalogue. Mirrors the UI's `StoreItem` exactly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(
        id,
        name,
        summary,
        source,
        publisher,
        author,
        author_url,
        verified,
        category,
        install_ref
    ),
    copy(kind),
    set(kind, install_ref),
    build
)]
pub struct StoreItem {
    id: String,
    kind: StoreKind,
    name: String,
    summary: String,
    source: String,
    publisher: String,
    /// Who wrote it: their account on a forge, and its address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    author: Option<String>,
    #[serde(default, rename = "authorUrl", skip_serializing_if = "Option::is_none")]
    author_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    verified: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    category: Option<String>,
    #[serde(rename = "installRef")]
    install_ref: String,
    #[serde(default, rename = "iconUrl", skip_serializing_if = "Option::is_none")]
    icon_url: Option<String>,
}

impl StoreItem {
    /// An entry's id: `prefix`, then `raw` with everything that is not safe
    /// in an id turned into colons.
    #[must_use]
    pub fn id_for(prefix: &str, raw: &str) -> String {
        let slug: String = raw
            .chars()
            .map(|letter| {
                if letter.is_ascii_alphanumeric() || matches!(letter, '-' | '_' | '.') {
                    letter
                } else {
                    ':'
                }
            })
            .collect();
        let slug = slug.trim_matches(':');
        let slug = if slug.is_empty() { "unnamed" } else { slug };
        format!("{prefix}:{slug}")
    }

    /// A configuration of this box, which is in no catalogue.
    #[must_use]
    pub fn config(id: &str) -> Self {
        let name = id.rsplit(':').next().unwrap_or(id);
        Self {
            id: id.to_string(),
            kind: StoreKind::Config,
            name: name.into(),
            summary: "A configuration from this box, shared with an assistant or a signed link."
                .into(),
            source: "This box".into(),
            publisher: "LosOS".into(),
            author: None,
            author_url: None,
            verified: None,
            category: Some("config".into()),
            install_ref: id.into(),
            icon_url: None,
        }
    }
}

/// Answer of `GET /api/store/{mcps,services,skills}`. `Gate` is the
/// connection gate as the pages draw it, which lososd reads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(
    get(items, total, refreshing, unread),
    copy(kind),
    set(gate),
    take(items),
    build
)]
pub struct StoreList<Gate> {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    kind: Option<StoreKind>,
    items: Vec<StoreItem>,
    total: usize,
    /// On the MCP list only: whether add-ons may be installed and run on
    /// this box now. Browsing stays open either way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    gate: Option<Gate>,
    /// Some source is being read now; asking again soon shows more.
    refreshing: bool,
    /// The sources that did not answer and have nothing kept.
    unread: Vec<String>,
}
