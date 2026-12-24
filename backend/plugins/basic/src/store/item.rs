//! One thing of a catalogue: what it is called, what it does, who it comes
//! from, and Install or Remove.

use super::Store;
use crate::encode;
use alloc::{format, vec::Vec};
use losos_page::html::{el, El, Html};
use losos_page::i18n::Var;
use losos_page::icons;
use losos_page::table::Table;
use losos_page::ui::{self, Size, Variant};
use serde_json::Value;

impl Store<'_> {
    /// A row; `from` is the field its third column shows.
    pub(super) fn item(&self, item: &Value, from: &str) -> El {
        let text = |key: &str| item[key].as_str().unwrap_or_default();
        let verified = (item["verified"] == true).then(|| {
            el("span")
                .class("shrink-0 text-ok")
                .attr("role", "img")
                .attr("aria-label", &self.messages().t("store.verified"))
                .child(ui::icon(icons::CHECKMARK_CIRCLE_02, 14, ""))
                .render()
        });
        Table::row()
            .attr("data-testid", "store-item")
            .attr("data-item-id", text("id"))
            .child(
                Table::cell("max-w-56 truncate font-medium text-ink max-sm:max-w-44")
                    .attr("title", text("summary"))
                    .text(text("name")),
            )
            .child(
                Table::cell("w-full max-w-80 truncate text-muted max-md:hidden")
                    .text(text("summary")),
            )
            .child(
                Table::cell("max-w-52 text-muted max-sm:hidden").child(
                    el("span")
                        .class("flex min-w-0 items-center gap-1.5")
                        .child(el("span").class("truncate").text(text(from)))
                        .child(verified),
                ),
            )
            .child(Table::actions(self.item_buttons(item)))
    }

    /// Remove once it is there, and Install while there is a place left.
    fn item_buttons(&self, item: &Value) -> Html {
        let m = self.messages();
        let name = item["name"].as_str().unwrap_or_default();
        let records: Vec<&Value> = self.shelf.records(item).collect();
        let kind = item["kind"].as_str().unwrap_or_default();
        let mut out = Html::new();
        match records.as_slice() {
            [_, ..] if kind == "template" => out.push(self.template_folder(item)),
            [record] => out.push(self.remove_button(record)),
            _ => {}
        }
        let places = if matches!(kind, "mcp" | "skill") {
            self.shelf.assistants().len()
        } else {
            1
        };
        if !records.is_empty() && records.len() >= places {
            return out;
        }
        let label = m.tv("store.installLabel", &[("name", Var::from(name))]);
        let id = item["id"].as_str().unwrap_or_default();
        out.with(if self.shelf.gate().is_some() {
            Html::from(
                ui::button(Variant::Secondary, Size::Sm)
                    .flag("disabled", true)
                    .attr("aria-label", &label)
                    .text(&m.t("store.install")),
            )
        } else if kind == "template" {
            self.form("install", id, Variant::Secondary, "store.install", &label)
        } else {
            ui::link_button(&self.with("install", id), Variant::Secondary, Size::Sm)
                .attr("aria-label", &label)
                .attr("data-testid", "store-install")
                .text(&m.t("store.install"))
                .into()
        })
    }

    /// The folder of LosOS Cloud a template was copied to.
    fn template_folder(&self, item: &Value) -> Html {
        let country = item["publisher"].as_str().unwrap_or_default();
        let folder = format!("/cloud/files/Templates/{}", encode(country));
        ui::link_button(&folder, Variant::Ghost, Size::Sm)
            .text(&self.messages().t("storeTemplates.open"))
            .into()
    }
}
