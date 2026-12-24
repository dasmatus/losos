//! What the store keeps of an install, and the answers about it.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use losos_apps_core::RunAs;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{InstallRequest, InstallTarget, Launch, StoreItem, StoreKind};

/// One installed entry. Mirrors the UI's `StoreInstalled`: `id` is the
/// installation's own id, never the catalog item's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoreInstalled {
    pub id: String,
    #[serde(rename = "itemId")]
    pub item_id: String,
    pub kind: StoreKind,
    pub name: String,
    pub source: String,
    pub publisher: String,
    #[serde(rename = "installRef")]
    pub install_ref: String,
    pub target: InstallTarget,
    #[serde(
        default,
        rename = "assistantSlug",
        skip_serializing_if = "Option::is_none"
    )]
    pub assistant_slug: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<Value>,
    #[serde(rename = "installedAt")]
    pub installed_at: String,
    /// The LosOS Cloud account a template was copied into: a template is
    /// one person's, the rest of the store is the box's.
    #[serde(default, rename = "cloudUser", skip_serializing_if = "Option::is_none")]
    pub cloud_user: Option<String>,
    /// How the sync worker (modules/store/) starts it: `npm`, `pip`,
    /// `cargo`, `oci` or `dockerhub`. Absent on a skill or a config, which
    /// run nothing, and on records an older build wrote.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runtime: Option<String>,
    /// The package or the fully qualified image the runtime takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package: Option<String>,
    /// The program and its arguments, when the package's own default is not
    /// the server (a folder to serve, a database path).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub command: Vec<String>,
    /// The account a service runs as; absent on anything else and on
    /// records an older build wrote, which run as `notshared`.
    #[serde(default, rename = "runAs", skip_serializing_if = "Option::is_none")]
    pub run_as: Option<RunAs>,
}

impl StoreInstalled {
    /// Whether the person whose LosOS Cloud is `viewer` sees this record:
    /// a template only by whoever it was copied for (an older record, with
    /// no name, was the owner's), everything else by everyone.
    #[must_use]
    pub fn seen_by(&self, viewer: &str) -> bool {
        self.kind != StoreKind::Template
            || self
                .cloud_user
                .as_deref()
                .unwrap_or(RunAs::Notshared.as_str())
                == viewer
    }
}

/// An install every check has passed, about to be recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewInstall<'a> {
    pub id: String,
    pub item: StoreItem,
    pub request: &'a InstallRequest,
    /// How the box runs it, or nothing for an entry that runs nothing.
    pub launch: Option<Launch>,
    pub run_as: Option<RunAs>,
    pub cloud_user: Option<&'a str>,
    /// The time now, as RFC 3339.
    pub installed_at: String,
}

impl NewInstall<'_> {
    /// The record the store keeps of it.
    #[must_use]
    pub fn record(self) -> StoreInstalled {
        let (runtime, package, command) = match self.launch {
            Some(launch) => (
                Some(launch.runtime.as_str().to_string()),
                Some(launch.package),
                launch.command,
            ),
            None => (None, None, Vec::new()),
        };
        StoreInstalled {
            id: self.id,
            item_id: self.item.id,
            kind: self.item.kind,
            name: self.item.name,
            source: self.item.source,
            publisher: self.item.publisher,
            install_ref: self.item.install_ref,
            target: self.request.target,
            assistant_slug: self.request.assistant_slug.clone(),
            values: self.request.values.clone(),
            installed_at: self.installed_at,
            cloud_user: self.cloud_user.map(str::to_string),
            runtime,
            package,
            command,
            run_as: self.run_as,
        }
    }
}

/// Answer of `GET /api/store/installed`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StoreInstalledList {
    pub items: Vec<StoreInstalled>,
    pub total: usize,
}

/// Answer of a delete.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StoreRemoval {
    pub id: String,
    pub deleted: bool,
}
