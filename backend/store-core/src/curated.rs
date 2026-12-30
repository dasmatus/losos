//! What an install names: the catalogue its id belongs to, and the row it
//! falls back to when that catalogue no longer lists it.

use alloc::vec::Vec;

use crate::{
    templates::Template, CuratedMcp, CuratedSkill, Invalid, ListedService, StoreItem, Taken,
};

/// Where an item's id says it comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Named {
    Mcp,
    Service,
    Skill,
    Template,
    /// A configuration of this box, which no catalogue lists.
    Config,
}

impl Named {
    /// # Errors
    /// The id belongs to none of them.
    pub fn of(id: &str) -> Result<Self, Invalid> {
        [
            ("mcp:", Self::Mcp),
            ("service:", Self::Service),
            ("skill:", Self::Skill),
            ("template:", Self::Template),
        ]
        .into_iter()
        .find(|(prefix, _)| id.starts_with(prefix))
        .map(|(_, named)| named)
        .or_else(|| (id.starts_with("tag-") || id.contains(':')).then_some(Self::Config))
        .ok_or_else(|| Invalid::new("unknown catalog item".into()))
    }

    /// The row checked in with the box for `id`. A curated id stays
    /// installable after the live catalogue answers again: a box may have
    /// recorded it while upstream was down.
    /// # Errors
    /// Nothing checked in has that id.
    pub fn checked_in(self, id: &str, taken: &Taken) -> Result<StoreItem, Invalid> {
        let rows = match self {
            Self::Mcp if id.starts_with("mcp:curated:") => CuratedMcp::items(),
            Self::Skill if id.starts_with("skill:curated:") => CuratedSkill::items(taken),
            Self::Template => Template::from_id(id)
                .map(Template::item)
                .into_iter()
                .collect(),
            Self::Service => ListedService::items(),
            Self::Config => return Ok(StoreItem::config(id)),
            Self::Mcp | Self::Skill => Vec::new(),
        };
        rows.into_iter()
            .find(|item| *item.id() == id)
            .ok_or_else(Invalid::not_offered)
    }
}
