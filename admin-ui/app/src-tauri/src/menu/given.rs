//! What a page of the box gives the menu bar: the places of its sidebar and
//! the actions of the app open in it. A page writes both, so each is held
//! to a sensible size and a place to the box's own addresses.

use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize, losos_fields::Fields)]
#[fields(get)]
#[serde(default)]
pub(super) struct Given {
    pages: Vec<Page>,
    app: Open,
}

/// A place, and the ones it folds away.
#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize, losos_fields::Fields)]
#[fields(get)]
#[serde(default)]
pub(super) struct Page {
    label: String,
    to: String,
    children: Vec<Page>,
}

/// The app open in the page.
#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize, losos_fields::Fields)]
#[fields(get)]
#[serde(default)]
pub(super) struct Open {
    name: String,
    actions: Vec<Choice>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize, losos_fields::Fields)]
#[fields(get)]
#[serde(default)]
pub(super) struct Choice {
    id: String,
    title: String,
}

impl Given {
    pub(super) fn read(said: &Value) -> Given {
        let mut given = Given::deserialize(said).unwrap_or_default();
        Page::held(&mut given.pages);
        let open = &mut given.app;
        open.name = Given::line(&open.name);
        open.actions
            .retain(|choice| !choice.id.is_empty() && choice.id.len() <= 200);
        open.actions.truncate(80);
        for choice in &mut open.actions {
            choice.title = Given::line(&choice.title);
        }
        given
    }

    /// One line of a menu.
    fn line(text: &str) -> String {
        text.chars()
            .filter(|letter| !letter.is_control())
            .take(80)
            .collect()
    }
}

impl Page {
    fn held(pages: &mut Vec<Page>) {
        pages.retain(Page::fits);
        pages.truncate(40);
        for page in pages {
            page.label = Given::line(&page.label);
            Page::held(&mut page.children);
            for child in &mut page.children {
                child.children.clear();
            }
        }
    }

    /// Whether it is on the box itself: `//elsewhere` would not be.
    fn fits(&self) -> bool {
        let mut start = self.to.chars();
        start.next() == Some('/')
            && !matches!(start.next(), Some('/' | '\\'))
            && self.to.len() <= 500
            && !self.label.is_empty()
    }
}

#[cfg(test)]
mod tests;
