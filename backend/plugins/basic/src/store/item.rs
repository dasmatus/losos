//! One thing of a catalogue: what it is called, what it does, who it comes
//! from, and Install or Remove.

use super::{catalogue::Column, Store};
use crate::encode;
use alloc::{format, vec::Vec};
use losos_page::html::{el, El, Html};
use losos_page::i18n::Var;
use losos_page::icons;
use losos_page::table::Table;
use losos_page::ui::{self, Size, Variant};
use serde_json::Value;

impl Store<'_> {
    /// A row; `from` is what its middle column shows.
    pub(super) fn item(&self, item: &Value, from: Column) -> El {
        let text = |key: &str| item[key].as_str().unwrap_or_default();
        Table::row()
            .attr("data-testid", "store-item")
            .attr("data-item-id", text("id"))
            .child(
                Table::cell("w-full max-w-0 truncate font-medium")
                    .attr("title", text("summary"))
                    .text(text("name")),
            )
            .child(Table::cell(from.classes()).child(match from {
                Column::Author => Self::author(item),
                _ => self.publisher(item, text(from.field())),
            }))
            .child(Table::actions(self.item_buttons(item)))
    }

    /// The author, whose name leads to their account on the forge.
    fn author(item: &Value) -> El {
        let publisher = item["publisher"].as_str().unwrap_or_default();
        let name = item["author"].as_str().unwrap_or(publisher);
        match item["authorUrl"].as_str() {
            Some(address) if address.starts_with("https://") => el("a")
                .attr("href", address)
                .attr("rel", "noreferrer")
                .class("block w-fit max-w-full truncate text-ink underline underline-offset-2")
                .attr("data-testid", "store-author")
                .text(name),
            _ => el("span").class("block truncate").text(name),
        }
    }

    /// The publisher or the repository, and whether the source checked it.
    fn publisher(&self, item: &Value, name: &str) -> El {
        let verified = (item["verified"] == true).then(|| {
            el("span")
                .class("shrink-0 text-ok")
                .attr("role", "img")
                .attr("aria-label", &self.messages().t("store.verified"))
                .child(ui::icon(icons::CHECKMARK_CIRCLE_02, 14, ""))
                .render()
        });
        el("span")
            .class("flex min-w-0 items-center gap-1.5")
            .child(el("span").class("truncate").text(name))
            .child(verified)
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
