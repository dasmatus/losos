//! What the store keeps of an install, and the answers about it.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};
use losos_apps_core::RunAs;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{InstallRequest, InstallTarget, Launch, OwnCompose, StoreItem, StoreKind};

/// One installed entry. Mirrors the UI's `StoreInstalled`: `id` is the
/// installation's own id, never the catalog item's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(
        id,
        item_id,
        name,
        install_ref,
        assistant_slug,
        values,
        runtime,
        package,
        compose
    ),
    copy(kind, target, run_as),
    set(values, compose)
)]
pub struct StoreInstalled {
    id: String,
    #[serde(rename = "itemId")]
    item_id: String,
    kind: StoreKind,
    name: String,
    source: String,
    publisher: String,
    #[serde(rename = "installRef")]
    install_ref: String,
    target: InstallTarget,
    #[serde(
        default,
        rename = "assistantSlug",
        skip_serializing_if = "Option::is_none"
    )]
    assistant_slug: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    values: Option<Value>,
    #[serde(rename = "installedAt")]
    installed_at: String,
    /// The LosOS Cloud account a template was copied into: a template is
    /// one person's, the rest of the store is the box's.
    #[serde(default, rename = "cloudUser", skip_serializing_if = "Option::is_none")]
    cloud_user: Option<String>,
    /// How the sync worker (modules/store/) starts it: `npm`, `pip`,
    /// `cargo`, `oci` or `dockerhub`. Absent on a skill or a config, which
    /// run nothing, and on records an older build wrote.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    runtime: Option<String>,
    /// The package or the fully qualified image the runtime takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    package: Option<String>,
    /// The program and its arguments, when the package's own default is not
    /// the server (a folder to serve, a database path).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    command: Vec<String>,
    /// The account a service runs as; absent on anything else and on
    /// records an older build wrote, which run as `notshared`.
    #[serde(default, rename = "runAs", skip_serializing_if = "Option::is_none")]
    run_as: Option<RunAs>,
    /// The Compose file an administrator wrote for it, when there is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    compose: Option<OwnCompose>,
}

impl StoreInstalled {
    /// The value it was installed with under `key`, as its program reads it.
    #[must_use]
    pub fn value_text(&self, key: &str) -> Option<String> {
        match self.values.as_ref()?.get(key)? {
            Value::String(text) => Some(text.clone()),
            other => Some(other.to_string()),
        }
    }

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
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(build)]
pub struct NewInstall<'a> {
    id: String,
    item: StoreItem,
    request: &'a InstallRequest,
    /// How the box runs it, or nothing for an entry that runs nothing.
    launch: Option<Launch>,
    run_as: Option<RunAs>,
    cloud_user: Option<&'a str>,
    /// The time now, as RFC 3339.
    installed_at: String,
}

impl NewInstall<'_> {
    /// The record the store keeps of it.
    #[must_use]
    pub fn record(self) -> StoreInstalled {
        let (runtime, package, command) = match self.launch {
            Some(launch) => (
                Some(launch.runtime().as_str().to_string()),
                Some(launch.package().clone()),
                launch.command().clone(),
            ),
            None => (None, None, Vec::new()),
        };
        StoreInstalled {
            id: self.id,
            item_id: self.item.id().clone(),
            kind: self.item.kind(),
            name: self.item.name().clone(),
            source: self.item.source().clone(),
            publisher: self.item.publisher().clone(),
            install_ref: self.item.install_ref().clone(),
            target: self.request.target(),
            assistant_slug: self.request.assistant_slug().clone(),
            values: self.request.values().clone(),
            installed_at: self.installed_at,
            cloud_user: self.cloud_user.map(str::to_string),
            runtime,
            package,
            command,
            run_as: self.run_as,
            compose: None,
        }
    }
}

/// Answer of `GET /api/store/installed`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get, new)]
pub struct StoreInstalledList {
    items: Vec<StoreInstalled>,
    total: usize,
}

/// Answer of a delete.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get, new)]
pub struct StoreRemoval {
    id: String,
    deleted: bool,
}
