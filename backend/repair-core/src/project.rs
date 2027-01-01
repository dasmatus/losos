//! A project's own Compose file, found and made to run on this box (the
//! "lososifier"). No model has a part in it.

use alloc::string::String;

use serde_json::Value;

mod analysis;
mod env_merge;
mod lososifier;
mod made;
mod markdown;
mod page_port;
mod places;
mod reachable;
mod search;
mod service_rules;
mod unfit;
mod variables;
mod volume_names;

pub(crate) use lososifier::Lososifier;
pub(crate) use markdown::Markdown;
pub(crate) use page_port::PagePort;
pub(crate) use places::Places;
pub(crate) use unfit::Unfit;

/// A Compose file a project gives out, as this box can run it.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get, new)]
pub struct ProjectFile {
    /// The page it was found on, for a person to open.
    page: String,
    compose: Value,
}
