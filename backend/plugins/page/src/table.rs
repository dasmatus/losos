//! components/ui/table.tsx: rows of the same shape, straight on the page
//! with no card around them. On a phone the table scrolls sideways, not
//! the page.

use crate::html::{el, El, Html};
use alloc::vec::Vec;

/// A table being drawn: its columns first, then its rows.
pub struct Table {
    head: El,
    rows: Vec<El>,
}

impl Table {
    /// A table whose columns are `(title, classes)`.
    #[must_use]
    pub fn of(columns: &[(&str, &str)]) -> Self {
        let titles = columns.iter().map(|(title, classes)| {
            el("th")
                .attr("data-slot", "table-head")
                .class("h-9 px-3.5 text-left align-middle text-[12.5px] font-medium whitespace-nowrap text-muted")
                .class(classes)
                .text(title)
        });
        Self {
            head: el("tr")
                .attr("data-slot", "table-row")
                .class("border-b border-hair")
                .children(titles),
            rows: Vec::new(),
        }
    }

    /// The same table with one more last column, for the buttons of a row:
    /// its title is read out and not drawn.
    #[must_use]
    pub fn with_actions(mut self, title: &str) -> Self {
        self.head = self.head.child(
            el("th")
                .attr("data-slot", "table-head")
                .child(el("span").class("sr-only").text(title)),
        );
        self
    }

    /// A row, to fill with [`Table::cell`]s and [`Table::actions`].
    #[must_use]
    pub fn row() -> El {
        el("tr")
            .attr("data-slot", "table-row")
            .class("border-b border-hair transition-colors duration-150 hover:bg-sunk/50")
    }

    /// One cell of a row.
    #[must_use]
    pub fn cell(classes: &str) -> El {
        el("td")
            .attr("data-slot", "table-cell")
            .class("px-3.5 py-2.5 align-middle text-[13px] whitespace-nowrap")
            .class(classes)
    }

    /// The last cell of a row, with its buttons.
    #[must_use]
    pub fn actions(buttons: impl Into<Html>) -> El {
        el("td")
            .attr("data-slot", "table-cell")
            .class("px-3.5 py-1.5 text-right align-middle text-[13px] whitespace-nowrap")
            .child(
                el("span")
                    .class("inline-flex items-center gap-1.5")
                    .child(buttons),
            )
    }

    pub fn push(&mut self, row: El) {
        self.rows.push(row);
    }

    /// The table, under the name a test finds it by.
    #[must_use]
    pub fn drawn(self, testid: &str) -> Html {
        el("div")
            .attr("data-slot", "table-container")
            .class("relative w-full overflow-x-auto")
            .child(
                el("table")
                    .attr("data-slot", "table")
                    .attr("data-testid", testid)
                    .class("w-full caption-bottom text-sm")
                    .child(
                        el("thead")
                            .attr("data-slot", "table-header")
                            .child(self.head),
                    )
                    .child(
                        el("tbody")
                            .attr("data-slot", "table-body")
                            .class("[&_tr:last-child]:border-0")
                            .children(self.rows),
                    ),
            )
            .into()
    }
}
