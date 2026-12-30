//! Everything that came from the Store: what it is, where it went, when,
//! and the button that takes it away again.

use super::moment::Moment;
use super::Store;
use crate::encode;
use alloc::format;
use alloc::string::{String, ToString};
use losos_page::html::{el, El, Html};
use losos_page::i18n::Var;
use losos_page::store_view::StoreView;
use losos_page::table::Table;
use losos_page::ui::{self, Size, Variant};
use serde_json::Value;

impl Store<'_> {
    pub(super) fn installed(&self) -> Html {
        let m = self.messages();
        if self.shelf.installed().is_empty() {
            return Self::nothing(&m.t("store.noneInstalled"));
        }
        let mut table = Table::of(&[
            (&m.t("store.col.name"), ""),
            (&m.t("store.col.state"), ""),
            (&m.t("store.col.kind"), "max-sm:hidden"),
            (&m.t("store.col.place"), "max-md:hidden"),
            (&m.t("store.col.added"), "max-md:hidden"),
        ])
        .with_actions(&m.t("store.col.actions"));
        for record in self.shelf.installed() {
            table.push(self.record(record));
        }
        table.drawn("store-installed")
    }

    fn record(&self, record: &Value) -> El {
        let m = self.messages();
        let text = |key: &str| record[key].as_str().unwrap_or_default();
        let running = self.shelf.of_record(record);
        let mut buttons = running.map_or_default(|row| self.open_button(row));
        buttons.push(self.remove_button(record));
        Table::row()
            .attr("data-testid", "store-installed-item")
            .attr("data-item-id", text("itemId"))
            .child(Table::cell("w-full max-w-56 truncate font-medium text-ink").text(text("name")))
            .child(Table::cell("").child(running.map_or_default(|row| self.state(row))))
            .child(
                Table::cell("text-muted max-sm:hidden")
                    .text(&m.t(&format!("store.kind.{}", text("kind")))),
            )
            .child(Table::cell("text-muted max-md:hidden").text(&self.place(record)))
            .child(Table::cell("text-muted max-md:hidden").text(Moment::day(text("installedAt"))))
            .child(Table::actions(buttons))
    }

    /// Where a thing went: an assistant, all of them, or an account.
    fn place(&self, record: &Value) -> String {
        let m = self.messages();
        if record["target"] == "assistant" {
            let slug = record["assistantSlug"].as_str().unwrap_or_default();
            return self
                .shelf
                .assistants()
                .into_iter()
                .find(|(known, _)| known == slug)
                .map_or_else(|| slug.to_string(), |(_, name)| name);
        }
        match record["kind"].as_str() {
            Some("template") => "LosOS Cloud".to_string(),
            Some("service") => {
                let account = record["runAs"].as_str().unwrap_or("notshared");
                m.tv("storeRunAs.runsAs", &[("account", Var::from(account))])
            }
            _ => m.t("store.place.everyone"),
        }
    }

    /// Remove, for a record this person may take away: a service is the
    /// whole box's, so an administrator's alone.
    pub(super) fn remove_button(&self, record: &Value) -> Html {
        if record["kind"] == "service" && !self.ctx.me().admin() {
            return Html::new();
        }
        let name = record["name"].as_str().unwrap_or_default();
        let label = self
            .messages()
            .tv("store.removeLabel", &[("name", Var::from(name))]);
        let id = record["id"].as_str().unwrap_or_default();
        self.form("remove", id, Variant::Ghost, "store.remove", &label)
    }

    /// A form of one button, which sends `field` with `value`.
    pub(super) fn form(
        &self,
        field: &str,
        value: &str,
        look: Variant,
        words: &str,
        label: &str,
    ) -> Html {
        el("form")
            .attr("method", "post")
            .attr("action", &self.asked.view().href())
            .class("inline-flex")
            .child(
                ui::button(look, Size::Sm)
                    .attr("name", field)
                    .attr("value", value)
                    .attr("aria-label", label)
                    .attr("data-testid", &format!("store-{field}"))
                    .text(&self.messages().t(words)),
            )
            .into()
    }

    /// This page's address with `key` in its query, which opens a dialog.
    pub(super) fn with(&self, key: &str, value: &str) -> String {
        let sep = if self.asked.view() == StoreView::All {
            '?'
        } else {
            '&'
        };
        format!("{}{sep}{key}={}", self.asked.view().href(), encode(value))
    }
}
