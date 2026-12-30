//! What a page of the Store reads off the box before it draws.

use super::Asked;
use crate::host::Host;
use alloc::string::{String, ToString};
use alloc::{format, vec, vec::Vec};
use losos_page::store_view::StoreView;
use serde_json::Value;

/// The box's answers, each `Null` or empty when this page needs none.
#[derive(losos_fields::Fields)]
#[fields(get)]
pub(super) struct Shelf {
    /// The catalogue of this page; `None` when the box did not answer.
    list: Option<Value>,
    installed: Vec<Value>,
    /// The apps and the store's services on the box, with how each is doing.
    running: Vec<Value>,
    /// The box's Tag settings: its assistants and what can be shared.
    tag: Value,
    /// The configs this box shares; `None` when it did not answer.
    shares: Option<Vec<Value>>,
    /// The share that was opened.
    opened: Option<Value>,
}

impl Shelf {
    pub(super) fn read(host: &mut dyn Host, asked: &Asked, admin: bool) -> Self {
        let sharing = asked.view() == StoreView::Sharing;
        let rows = |answer: Option<Value>, key: &str| {
            answer.and_then(|value| value[key].as_array().cloned())
        };
        let list = Self::route(asked.view(), admin).and_then(|route| host.get(route));
        let token = asked.token().filter(|_| sharing);
        Self {
            list,
            installed: if sharing {
                Vec::new()
            } else {
                rows(host.get("/api/store/installed"), "items").unwrap_or_default()
            },
            running: if matches!(asked.view(), StoreView::All | StoreView::Installed) {
                rows(host.get("/api/services"), "services").unwrap_or_default()
            } else {
                Vec::new()
            },
            tag: host.get("/api/tag").unwrap_or_default(),
            shares: if sharing {
                rows(host.get("/api/store/shares"), "shares")
            } else {
                None
            },
            opened: token.and_then(|token| host.get(&format!("/api/store/share/{token}"))),
        }
    }

    /// Has the box read the sources that failed once more.
    pub(super) fn reread(host: &mut dyn Host, asked: &Asked, admin: bool) {
        if let Some(route) = Self::route(asked.view(), admin) {
            host.get(&format!("{route}?again=1"));
        }
    }

    /// The catalogue a page shows; the Store's own page previews one.
    fn route(view: StoreView, admin: bool) -> Option<&'static str> {
        match view {
            StoreView::Installed | StoreView::Sharing => None,
            StoreView::Skills => Some("/api/store/skills"),
            StoreView::Templates => Some("/api/store/templates"),
            view if view.whole_box() || (view == StoreView::All && admin) => {
                Some("/api/store/services")
            }
            _ => Some("/api/store/mcps"),
        }
    }

    /// The catalogue's rows.
    pub(super) fn items(&self) -> &[Value] {
        self.list
            .as_ref()
            .and_then(|list| list["items"].as_array())
            .map_or(&[], Vec::as_slice)
    }

    /// Sources that are still being read.
    pub(super) fn refreshing(&self) -> bool {
        self.list
            .as_ref()
            .is_some_and(|list| list["refreshing"] == true)
    }

    /// Something that is being installed, started or removed.
    pub(super) fn working(&self) -> bool {
        self.running.iter().any(|row| {
            let state = row["state"].as_str();
            matches!(state, Some("preparing" | "starting" | "removing"))
        })
    }

    /// How the service of this install record is doing.
    pub(super) fn of_record(&self, record: &Value) -> Option<&Value> {
        self.running
            .iter()
            .find(|row| row["kind"] == "service" && row["id"] == record["id"])
    }

    /// The sources that did not load.
    pub(super) fn unread(&self) -> Vec<&str> {
        self.list
            .as_ref()
            .and_then(|list| list["unread"].as_array())
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect()
    }

    /// Why add-ons are off right now, when the box says that they are.
    pub(super) fn gate(&self) -> Option<&str> {
        let gate = &self.list.as_ref()?["gate"];
        (gate["open"] == false).then(|| gate["reason"].as_str().unwrap_or_default())
    }

    /// Where `item` is installed already.
    pub(super) fn records<'s>(&'s self, item: &'s Value) -> impl Iterator<Item = &'s Value> {
        self.installed
            .iter()
            .filter(|record| record["itemId"] == item["id"])
    }

    /// The assistants that are switched on, as (slug, name).
    pub(super) fn assistants(&self) -> Vec<(String, String)> {
        let on: Vec<_> = self.tag["assistants"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|assistant| assistant["enabled"] != false)
            .filter_map(|assistant| {
                let slug = assistant["slug"].as_str().filter(|slug| !slug.is_empty())?;
                let name = assistant["display"]
                    .as_str()
                    .filter(|name| !name.trim().is_empty())
                    .unwrap_or(slug);
                Some((slug.to_string(), name.to_string()))
            })
            .collect();
        if on.is_empty() {
            vec![("losos-tag".to_string(), "LosOS Tag".to_string())]
        } else {
            on
        }
    }
}
