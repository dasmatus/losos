//! One pin.

use alloc::{format, string::String};
use serde::{Deserialize, Serialize};

/// One thing on the sidebar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Pin {
    /// An app tile of the Overview, by its id in the page's catalogue
    /// (`admin-ui/app/src/lib/apps.ts`): the apps of LosOS Cloud, LosOS
    /// Git and this page's settings.
    Tile { app: String },
    /// An app installed from the Apps search, by release name.
    App { release: String },
    /// A service installed from the store, by its install id (`ins-…`).
    Service { install: String },
    /// A file or folder in LosOS Cloud. `id` opens it; `path` names it.
    File { id: u64, path: String, folder: bool },
    /// A repository on LosOS Repos.
    Repo { owner: String, name: String },
    /// An issue of LosOS Repos's tracker, by its key (`LOS-12`).
    Issue { key: String },
    /// A project of LosOS Repos's tracker, by its key (`LOS`).
    Project { key: String },
}

impl Pin {
    /// What makes two pins the same pin.
    pub(super) fn key(&self) -> String {
        match self {
            Pin::Tile { app } => format!("tile:{app}"),
            Pin::App { release } => format!("app:{release}"),
            Pin::Service { install } => format!("service:{install}"),
            Pin::File { id, .. } => format!("file:{id}"),
            Pin::Repo { owner, name } => format!("repo:{owner}/{name}"),
            Pin::Issue { key } => format!("issue:{key}"),
            Pin::Project { key } => format!("project:{key}"),
        }
    }
}
