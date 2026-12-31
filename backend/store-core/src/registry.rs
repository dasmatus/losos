//! The `OpenChamber` integration registry, two TypeScript files read as data:
//! the entries and their English descriptions.

use alloc::{
    collections::BTreeMap,
    format,
    string::{String, ToString},
    vec::Vec,
};

use crate::{ts_text::Script, CatalogueUrl, LocalOnly, StoreItem, StoreKind, Taken};

/// The registry's two files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RegistryFile {
    Entries,
    Messages,
}

impl RegistryFile {
    /// Where the file is.
    #[must_use]
    pub fn url(self) -> &'static str {
        match self {
            Self::Entries => "https://raw.githubusercontent.com/openchamber/openchamber/main/packages/ui/src/lib/integrations-catalog/registry.ts",
            Self::Messages => "https://raw.githubusercontent.com/openchamber/openchamber/main/packages/ui/src/lib/i18n/messages/integrations-catalog.i18n.ts",
        }
    }
}

/// What is taken out of the registry's files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Registry;

impl Registry {
    /// Descriptions of `integrationsCatalog.entry.<id>.description` from the
    /// English message catalog. An unmapped key leaves the caller's fallback
    /// sentence; no locale other than `en` is read.
    #[must_use]
    pub fn descriptions(body: &str) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        let Some(start) = body.find("  en: {") else {
            return out;
        };
        let tail = &body[start..];
        let end = tail.find("\n  sk: {").unwrap_or(tail.len());
        let mut rest = &tail[..end];
        while let Some(at) = rest.find("'integrationsCatalog.entry.") {
            rest = &rest[at + 1..];
            let Some(quote_end) = rest.find("':") else {
                break;
            };
            let key = &rest[..quote_end];
            if !key.ends_with(".description") {
                continue;
            }
            if let Some(value) = Script::new(rest).quoted("': '") {
                out.insert(key.to_string(), value);
            }
            rest = &rest[quote_end..];
        }
        out
    }

    /// The rows of the `CATALOG_ENTRIES` array, read conservatively: only
    /// entries with an `mcp` component and a readable id become rows, and
    /// hosted endpoints and cloud-only rows never reach the UI.
    #[must_use]
    pub fn items(body: &str, descriptions: &BTreeMap<String, String>) -> Vec<StoreItem> {
        let Some(start) = body.find("export const CATALOG_ENTRIES") else {
            return Vec::new();
        };
        let taken = Taken::tools();
        // Top-level entries are the only objects at two-space indentation.
        body[start..]
            .split("\n  {\n")
            .skip(1)
            .filter_map(|chunk| Self::item(Script::new(chunk), descriptions, &taken))
            .filter(LocalOnly::takes)
            .collect()
    }

    fn item(
        entry: Script<'_>,
        descriptions: &BTreeMap<String, String>,
        taken: &Taken,
    ) -> Option<StoreItem> {
        let id = entry.quoted("    id: '")?;
        let name = entry.quoted("    name: '").unwrap_or_else(|| id.clone());
        if taken.holds(&id) || taken.holds(&name) {
            return None;
        }
        let install_ref = Self::install_ref(entry, &id)?;
        let publisher = entry
            .quoted("    publisher: '")
            .unwrap_or_else(|| "OpenChamber".into());
        Some(
            StoreItem::build()
                .id(StoreItem::id_for("mcp:openchamber", &id))
                .kind(StoreKind::Mcp)
                .name(name)
                .summary(
                    descriptions
                        .get(&format!("integrationsCatalog.entry.{id}.description"))
                        .cloned()
                        .unwrap_or_else(|| format!("An MCP server published by {publisher}.")),
                )
                .source("OpenChamber integrations".into())
                .publisher(publisher)
                .author(None)
                .author_url(None)
                .verified(Some(entry.value().contains("verified: true")))
                .category(
                    entry
                        .array("    categories")
                        .and_then(|list| list.quoted(""))
                        .or_else(|| Some("integrations".into())),
                )
                .install_ref(install_ref)
                .icon_url(None)
                .done(),
        )
    }

    /// How the entry's MCP is installed; `None` when it has none. A local
    /// command comes before a remote URL: an entry that can run on the box
    /// stays even if it also advertises a hosted endpoint.
    fn install_ref(entry: Script<'_>, id: &str) -> Option<String> {
        let components = entry.array("    components")?.value();
        let has_mcp = components
            .split("kind: '")
            .skip(1)
            .any(|piece| piece.split('\'').next() == Some("mcp"));
        if !has_mcp {
            return None;
        }
        let component = Script::new(components.split("kind: 'mcp'").nth(1).unwrap_or(""));
        let local = component
            .array("command")
            .map(|list| {
                list.value()
                    .split(',')
                    .filter_map(Script::array_item)
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .filter(|command| !command.is_empty())
            .map(|command| format!("local:{command}"));
        let remote = || {
            component
                .quoted("url: '")
                .and_then(|url| CatalogueUrl::http(&url, 500))
        };
        let homepage = || {
            entry
                .quoted("    homepage: '")
                .and_then(|url| CatalogueUrl::https(&url, 500))
        };
        Some(
            local
                .or_else(remote)
                .or_else(homepage)
                .unwrap_or_else(|| format!("openchamber:{id}")),
        )
    }
}
