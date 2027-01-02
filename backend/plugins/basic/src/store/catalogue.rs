//! The catalogues of the Store, each a table of the things there are
//! (`super::item` draws one of them).

use super::{groups::Group, Store};
use alloc::{format, vec::Vec};
use losos_page::fold::Fold;
use losos_page::html::{el, Html};
use losos_page::icons;
use losos_page::store_view::StoreView;
use losos_page::table::Table;
use losos_page::ui;
use serde_json::Value;

/// The middle column of a catalogue: where its rows come from.
#[derive(Clone, Copy)]
pub(super) enum Column {
    Author,
    Publisher,
    Repository,
    Country,
}

impl Column {
    fn title(self) -> &'static str {
        match self {
            Self::Author => "store.col.author",
            Self::Publisher => "store.col.publisher",
            Self::Repository => "store.col.repository",
            Self::Country => "store.col.country",
        }
    }

    /// An author is credited on a phone too.
    pub(super) fn classes(self) -> &'static str {
        match self {
            Self::Author => "max-w-52 max-sm:max-w-28",
            _ => "max-w-52 max-sm:hidden",
        }
    }

    pub(super) fn field(self) -> &'static str {
        match self {
            Self::Author => "author",
            Self::Repository => "source",
            Self::Publisher | Self::Country => "publisher",
        }
    }
}

impl Store<'_> {
    /// A page that is one catalogue.
    pub(super) fn catalogue(&self) -> Html {
        if self.shelf.list().is_none() {
            return self.retry("crit", &self.messages().t("store.failed"));
        }
        let category = self.asked.view().category();
        let items: Vec<&Value> = self
            .shelf
            .items()
            .iter()
            .filter(|item| category.is_none_or(|word| item["category"] == word))
            .collect();
        let from = if self.asked.view() == StoreView::Skills {
            Column::Repository
        } else if self.asked.view().whole_box() {
            Column::Author
        } else {
            Column::Publisher
        };
        self.gate()
            .with(self.unread())
            .with(self.rows(&items, from))
            .with(self.list_from())
    }

    /// Whose list the services are from, which its licence asks for.
    fn list_from(&self) -> Html {
        if !self.asked.view().whole_box() {
            return Html::new();
        }
        el("a")
            .attr("href", "https://awesome-selfhosted.net")
            .attr("rel", "noreferrer")
            .attr(
                "class",
                "self-start text-sm text-ink underline underline-offset-2",
            )
            .attr("data-testid", "store-list-from")
            .text(&self.messages().t("storeServices.listFrom"))
            .into()
    }

    /// The rows, or that there are none yet.
    fn rows(&self, items: &[&Value], from: Column) -> Html {
        let m = self.messages();
        if !items.is_empty() {
            self.table(items, from)
        } else if self.shelf.refreshing() {
            ui::Spinner::spinner(20, &m.t("store.loading"), "mx-auto my-16")
        } else {
            Self::nothing(&m.t("store.nothing"))
        }
    }

    /// The first rows of the catalogue the Store's own page previews that
    /// are not on the box yet.
    pub(super) fn preview(&self) -> Html {
        if self.shelf.list().is_none() {
            return self.retry("crit", &self.messages().t("store.failed"));
        }
        let items: Vec<&Value> = self
            .shelf
            .items()
            .iter()
            .filter(|item| self.shelf.records(item).next().is_none())
            .take(6)
            .collect();
        let services = items.iter().all(|item| item["kind"] == "service");
        self.rows(
            &items,
            if services {
                Column::Author
            } else {
                Column::Publisher
            },
        )
    }

    /// The document templates, a fold per kind of letter.
    pub(super) fn templates(&self) -> Html {
        let m = self.messages();
        if self.shelf.list().is_none() {
            return self.retry("crit", &m.t("store.failed"));
        }
        let mut out = self.unread();
        for family in ["letters", "academic", "company"] {
            let items: Vec<&Value> = self
                .shelf
                .items()
                .iter()
                .filter(|item| item["category"] == family)
                .collect();
            let title = m.t(&format!("storeTemplates.family.{family}"));
            let fold = if family == "letters" {
                Fold::open(&title)
            } else {
                Fold::folded(&title)
            };
            out.push(fold.child(self.rows(&items, Column::Country)));
        }
        out
    }

    /// Why add-ons are off, while they are.
    fn gate(&self) -> Html {
        let Some(reason) = self.shelf.gate() else {
            return Html::new();
        };
        let m = self.messages();
        let why = match reason {
            "secondaryPath" => "storeMcps.gate.secondaryPath",
            "unknownTier" => "storeMcps.gate.unknownTier",
            _ => "storeMcps.gate.noEdge",
        };
        ui::alert(
            "warn",
            Some(icons::ALERT_02),
            Some(&m.t("storeMcps.gate.title")),
            el("p").text(&m.t(why)),
        )
        .attr("data-testid", "store-mcps-gate")
        .into()
    }

    fn table(&self, items: &[&Value], from: Column) -> Html {
        let m = self.messages();
        let mut table = Table::of(&[
            (&m.t("store.col.name"), ""),
            (&m.t(from.title()), from.classes()),
        ])
        .with_actions(&m.t("store.col.actions"));
        if self.asked.view() == StoreView::Services {
            for group in Group::sorted(items) {
                let heading = Table::group(&m.t(&group.label()), 3)
                    .attr("data-testid", "store-group")
                    .attr("data-group", group.category());
                table.push(heading);
                for item in group.items() {
                    table.push(self.item(item, from));
                }
            }
        } else {
            for item in items {
                table.push(self.item(item, from));
            }
        }
        table.drawn("store-catalogue")
    }
}
