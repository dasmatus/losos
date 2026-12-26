//! What an install asks first: which assistant an add-on or a skill goes
//! to, or a service's name, the account it runs as and its settings.

use super::Store;
use alloc::string::{String, ToString};
use alloc::{format, vec::Vec};
use losos_page::html::{el, Html};
use losos_page::i18n::Var;
use losos_page::ui::{self, Variant};
use serde_json::Value;

/// The choice that is no assistant: the whole box. No slug holds a colon.
pub(super) enum Place {
    Everyone,
}

impl Place {
    pub(super) fn word(&self) -> &'static str {
        match self {
            Self::Everyone => "box:",
        }
    }
}

impl Store<'_> {
    /// The dialog for the entry `id` of this page's catalogue.
    pub(super) fn install_dialog(&self, id: &str) -> Html {
        let m = self.messages();
        let Some(item) = self.shelf.items().iter().find(|item| item["id"] == id) else {
            return Html::new();
        };
        let name = item["name"].as_str().unwrap_or_default();
        let fields = if item["kind"] == "service" {
            self.service_fields(name)
        } else {
            self.place_field(item)
        };
        let inner = ui::dialog_header(
            "store-dialog",
            &m.tv("store.installTitle", &[("name", Var::from(name))]),
            item["summary"].as_str().unwrap_or_default(),
        )
        .with(ui::hidden(
            "kind",
            item["kind"].as_str().unwrap_or_default(),
        ))
        .with(ui::hidden("title", name))
        .with(ui::dialog_body().class("flex flex-col gap-5").child(fields))
        .with(self.footer("install", Variant::Primary, &m.t("store.install")));
        self.dialog_form("install", id, inner)
    }

    /// The assistants that do not have it yet and, for an add-on, all.
    fn place_field(&self, item: &Value) -> Html {
        let m = self.messages();
        let has: Vec<&str> = self
            .shelf
            .records(item)
            .map(|record| {
                record["assistantSlug"]
                    .as_str()
                    .unwrap_or(Place::Everyone.word())
            })
            .collect();
        let mut places = self.shelf.assistants();
        if item["kind"] == "mcp" {
            places.push((
                Place::Everyone.word().to_string(),
                m.t("store.place.everyone"),
            ));
        }
        places.retain(|(slug, _)| !has.contains(&slug.as_str()));
        ui::field()
            .child(ui::field_label("store-place", &m.t("store.place.label")))
            .child(ui::native_select("store-place", "place", &places, ""))
            .into()
    }

    fn service_fields(&self, title: &str) -> Html {
        let m = self.messages();
        let open = self
            .shelf
            .list
            .as_ref()
            .and_then(|list| list["runAs"].as_array());
        let accounts: Vec<(String, String)> = ["notshared", "shared", "kindashared"]
            .into_iter()
            .filter(|account| {
                *account == "notshared"
                    || open.is_some_and(|open| open.iter().any(|word| word == account))
            })
            .map(|account| (account.to_string(), m.t(&format!("storeRunAs.{account}"))))
            .collect();
        let name = ui::field()
            .child(ui::field_label(
                "store-name",
                &m.t("storeServices.install.name"),
            ))
            .child(
                ui::input("store-name", "name", &Self::service_name(title))
                    .attr("required", "")
                    .attr("maxlength", "40")
                    .attr("pattern", "[a-z]([a-z0-9\\-]{0,38}[a-z0-9])?")
                    .attr("title", &m.t("storeServices.install.nameHint")),
            );
        let account = ui::field()
            .child(ui::field_label("store-account", &m.t("storeRunAs.label")))
            .child(ui::native_select(
                "store-account",
                "runAs",
                &accounts,
                "notshared",
            ));
        Html::from(name).with(account).with(self.settings_fields())
    }

    /// Three settings to fill in or leave empty: without a script there is
    /// no button that adds one more.
    fn settings_fields(&self) -> Html {
        let m = self.messages();
        let key = m.t("storeServices.install.key");
        let value = m.t("storeServices.install.value");
        let rows = (0..3).map(|row| {
            let input = |name: &str, label: &str| {
                ui::input(&format!("store-{name}-{row}"), name, "")
                    .attr("aria-label", label)
                    .attr("placeholder", label)
            };
            el("div")
                .class("flex items-center gap-2")
                .child(input("key", &key))
                .child(input("value", &value))
        });
        el("fieldset")
            .class("flex flex-col gap-2")
            .child(
                el("legend")
                    .class("mb-1 text-sm font-medium text-ink")
                    .text(&m.t("storeServices.install.configuration")),
            )
            .children(rows)
            .into()
    }

    /// A name to start from, made of the service's own.
    fn service_name(title: &str) -> String {
        let mut slug = String::new();
        for letter in title.to_lowercase().chars() {
            if letter.is_ascii_lowercase() || (letter.is_ascii_digit() && !slug.is_empty()) {
                slug.push(letter);
            } else if !slug.is_empty() && !slug.ends_with('-') {
                slug.push('-');
            }
        }
        slug.truncate(40);
        let slug = slug.trim_end_matches('-');
        if slug.is_empty() {
            "service".to_string()
        } else {
            slug.to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Store;

    #[test]
    fn a_service_starts_with_a_name_the_box_takes() {
        assert_eq!(Store::service_name("Home Assistant"), "home-assistant");
        assert_eq!(Store::service_name("7zip & more!"), "zip-more");
        assert_eq!(Store::service_name("!!!"), "service");
    }
}
