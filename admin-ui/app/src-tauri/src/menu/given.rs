//! What a page of the box gives the menu bar: the places of its sidebar and
//! the actions of the app open in it. A page writes both, so each is held
//! to a sensible size and a place to the box's own addresses.

use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub(super) struct Given {
    pub(super) pages: Vec<Page>,
    pub(super) app: Open,
}

/// A place, and the ones it folds away.
#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub(super) struct Page {
    pub(super) label: String,
    pub(super) to: String,
    pub(super) children: Vec<Page>,
}

/// The app open in the page.
#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub(super) struct Open {
    pub(super) name: String,
    pub(super) actions: Vec<Choice>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub(super) struct Choice {
    pub(super) id: String,
    pub(super) title: String,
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
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_sidebars_places_are_read_with_what_they_fold_away() {
        let page = |label: &str, to: &str, children: Value| json!({ "label": label, "to": to, "children": children });
        let mesh = page(
            "Mesh",
            "/mesh",
            json!([page("Market", "/market", json!([]))]),
        );
        let actions = json!([{ "id": "bold", "title": "Bold" }]);
        let given = Given::read(
            &json!({ "pages": [mesh], "app": { "name": "Office", "actions": actions } }),
        );
        assert_eq!(given.pages[0].children[0].to, "/market");
        assert_eq!(given.app.actions[0].title, "Bold");
    }

    #[test]
    fn a_place_off_the_box_is_left_out() {
        for to in [
            "https://elsewhere.example",
            "//elsewhere.example",
            "/\\elsewhere",
            "javascript:1",
            "",
        ] {
            let given = Given::read(&json!({ "pages": [{ "label": "Away", "to": to }] }));
            assert_eq!(given, Given::default(), "{to}");
        }
    }

    #[test]
    fn a_page_cannot_fill_the_menu_bar() {
        let pages = vec![json!({ "label": "x\n".repeat(900), "to": "/" }); 900];
        let given = Given::read(&json!({ "pages": pages }));
        assert_eq!((given.pages.len(), given.pages[0].label.len()), (40, 80));
        assert_eq!(Given::read(&json!("nonsense")), Given::default());
    }
}
