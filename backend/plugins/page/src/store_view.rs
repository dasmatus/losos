//! The pages of the Store (admin-ui/app/src/store/views.ts), which the
//! sidebar lists under it. The script page and this one take the same
//! `?view=`, so an address opens the same page in both.

use crate::i18n::Messages;
use crate::icons;
use crate::shell::{self, NavEntry};
use alloc::string::{String, ToString};
use alloc::{format, vec::Vec};

/// One page of the Store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreView {
    All,
    Installed,
    Mcp,
    Services,
    Automation,
    Files,
    Media,
    Skills,
    Templates,
    Sharing,
}

impl StoreView {
    /// Every page, in the sidebar's order.
    #[must_use]
    pub fn every() -> [Self; 10] {
        [
            Self::All,
            Self::Installed,
            Self::Mcp,
            Self::Services,
            Self::Automation,
            Self::Files,
            Self::Media,
            Self::Skills,
            Self::Templates,
            Self::Sharing,
        ]
    }

    /// The word `?view=` takes.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Installed => "installed",
            Self::Mcp => "mcp",
            Self::Services => "services",
            Self::Automation => "automation",
            Self::Files => "files",
            Self::Media => "media",
            Self::Skills => "skills",
            Self::Templates => "templates",
            Self::Sharing => "sharing",
        }
    }

    /// The page `?view=` names. A word that names none, or a page of the
    /// whole box for a person who is no administrator, is the Store's own.
    #[must_use]
    pub fn asked(word: Option<&str>, admin: bool) -> Self {
        Self::every()
            .into_iter()
            .find(|view| Some(view.id()) == word && (admin || !view.whole_box()))
            .unwrap_or(Self::All)
    }

    /// Whether the page is about services, which are the whole box's.
    #[must_use]
    pub fn whole_box(self) -> bool {
        matches!(
            self,
            Self::Services | Self::Automation | Self::Files | Self::Media
        )
    }

    /// The one category of services the page shows, if it shows one.
    #[must_use]
    pub fn category(self) -> Option<&'static str> {
        matches!(self, Self::Automation | Self::Files | Self::Media).then(|| self.id())
    }

    /// The page's title in the message catalogue.
    #[must_use]
    pub fn label(self) -> String {
        match self {
            Self::All => "shell.nav.apps".to_string(),
            view => format!("store.view.{}", view.id()),
        }
    }

    /// The page's address under `/basic/`.
    #[must_use]
    pub fn href(self) -> String {
        match self {
            Self::All => shell::href("/apps"),
            view => format!("{}?view={}", shell::href("/apps"), view.id()),
        }
    }

    fn glyph(self) -> &'static str {
        match self {
            Self::All => icons::LAYOUT_GRID,
            Self::Installed => icons::CHECKMARK_CIRCLE_02,
            Self::Mcp => {
                r#"<g stroke-linecap="round" stroke-linejoin="round"><path d="M7 6L7 6.5C7 6.7761 6.7761 7 6.5 7L5 7C3.8954 7 3 7.8954 3 9L3 10.5C3 10.7761 3.2239 11 3.5 11L4 11C5.6569 11 7 12.3431 7 14C7 15.6569 5.6569 17 4 17L3.5 17C3.2239 17 3 17.2239 3 17.5L3 19C3 20.1046 3.8954 21 5 21L15 21C16.1046 21 17 20.1046 17 19L17 17.5C17 17.2239 17.2239 17 17.5 17L18 17C19.6569 17 21 15.6569 21 14C21 12.3431 19.6569 11 18 11L17.5 11C17.2239 11 17 10.7761 17 10.5L17 9C17 7.8954 16.1046 7 15 7L13.5 7C13.2239 7 13 6.7761 13 6.5L13 6C13 4.3431 11.6569 3 10 3C8.3431 3 7 4.3431 7 6Z"></path></g>"#
            }
            Self::Services => {
                r#"<g stroke-linecap="round" stroke-linejoin="round"><path d="M6 2L18 2C19.1046 2 20 2.8954 20 4L20 8C20 9.1046 19.1046 10 18 10L6 10C4.8954 10 4 9.1046 4 8L4 4C4 2.8954 4.8954 2 6 2ZM6 14L18 14C19.1046 14 20 14.8954 20 16L20 20C20 21.1046 19.1046 22 18 22L6 22C4.8954 22 4 21.1046 4 20L4 16C4 14.8954 4.8954 14 6 14ZM8 6H8.01M12 6H12.01M8 18H8.01M12 18H12.01"></path></g>"#
            }
            Self::Automation => icons::FLOWCHART,
            Self::Files => icons::FOLDER_01,
            Self::Media => icons::IMAGE_01,
            Self::Skills => {
                r#"<g stroke-linecap="round" stroke-linejoin="round"><path d="M6 3L15 3L21 9L21 18C21 19.6569 19.6569 21 18 21L6 21C4.3431 21 3 19.6569 3 18L3 6C3 4.3431 4.3431 3 6 3ZM15 3L15 6C15 7.6569 16.3431 9 18 9L21 9"></path></g>"#
            }
            Self::Templates => icons::DOC_01,
            Self::Sharing => icons::SHARE_08,
        }
    }

    /// The Store's subitems in the sidebar: none for a person whom the
    /// Store is not `open` to.
    #[must_use]
    pub fn entries(messages: &Messages, admin: bool, open: bool) -> Vec<NavEntry> {
        Self::every()
            .into_iter()
            .filter(|view| open && *view != Self::All && (admin || !view.whole_box()))
            .map(|view| NavEntry {
                key: format!("apps-{}", view.id()),
                href: Some(view.href()),
                label: messages.t(&view.label()),
                glyph: view.glyph(),
                ..NavEntry::default()
            })
            .collect()
    }

    /// Marks this page in `nav` as the one on screen.
    pub fn mark(self, nav: &mut [NavEntry]) {
        if let Some(store) = nav.iter_mut().find(|entry| entry.key == "apps") {
            store.current = self == Self::All;
            for child in &mut store.children {
                child.current = child.href == Some(self.href());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::StoreView;

    #[test]
    fn a_page_is_found_by_its_word_and_kept_from_who_may_not_open_it() {
        for view in StoreView::every() {
            assert_eq!(StoreView::asked(Some(view.id()), true), view);
        }
        assert_eq!(StoreView::asked(Some("media"), false), StoreView::All);
        assert_eq!(StoreView::asked(Some("skills"), false), StoreView::Skills);
        assert_eq!(StoreView::asked(Some("nowhere"), true), StoreView::All);
        assert_eq!(StoreView::asked(None, true), StoreView::All);
    }
}
