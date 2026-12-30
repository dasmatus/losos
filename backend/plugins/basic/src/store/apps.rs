//! The Store's own page: the apps and services on the box, with the question
//! that comes before removing an app, and what else there is for it.

use super::Store;
use alloc::format;
use losos_page::html::{el, El, Html};
use losos_page::i18n::Var;
use losos_page::pin_links::PinLinks;
use losos_page::store_view::StoreView;
use losos_page::table::Table;
use losos_page::ui::{self, Size, Tone, Variant};
use serde_json::Value;

impl Store<'_> {
    pub(super) fn landing(&self) -> Html {
        let m = self.messages();
        let mut out = Html::new();
        if !self.shelf.running().is_empty() {
            out.push(Self::section(
                &m.t("deployed.title"),
                Html::new(),
                self.apps(),
            ));
        }
        let all = if self.ctx.me().admin() {
            StoreView::Services
        } else {
            StoreView::Mcp
        };
        let view_all = ui::link_button(&all.href(), Variant::Ghost, Size::Sm)
            .text(&m.t("store.viewAll"))
            .into();
        out.with(Self::section(
            &m.t("store.recommended"),
            view_all,
            self.preview(),
        ))
    }

    fn apps(&self) -> Html {
        let m = self.messages();
        let mut table = Table::of(&[
            (&m.t("store.col.name"), ""),
            (&m.t("store.col.state"), ""),
            (&m.t("store.col.account"), "max-md:hidden"),
        ])
        .with_actions(&m.t("store.col.actions"));
        for app in self.shelf.running() {
            table.push(self.app(app));
        }
        table.drawn("box-apps")
    }

    fn app(&self, app: &Value) -> El {
        let m = self.messages();
        let text = |key: &str| app[key].as_str().unwrap_or_default();
        let mut buttons = self.open_button(app);
        if app["kind"] == "service" {
            buttons.push(self.remove_button(app));
        } else if !matches!(text("state"), "preparing" | "removing") {
            buttons.push(
                ui::link_button(&self.with("remove", text("id")), Variant::Ghost, Size::Sm)
                    .attr("data-testid", "box-app-remove")
                    .text(&m.t("install.remove")),
            );
        }
        Table::row()
            .attr("data-testid", "box-app")
            .attr("data-key", text("key"))
            .child(
                Table::cell("w-full max-w-56 truncate font-medium text-ink max-sm:max-w-32")
                    .text(text("name")),
            )
            .child(Table::cell("").child(self.state(app)))
            .child(Table::cell("text-muted max-md:hidden").text(text("runAs")))
            .child(Table::actions(buttons))
    }

    /// How an app or a service is doing, and why when it does not run.
    pub(super) fn state(&self, row: &Value) -> Html {
        let m = self.messages();
        let state = row["state"].as_str().unwrap_or("unknown");
        let tone = match state {
            "running" => Tone::Ok,
            "failed" => Tone::Crit,
            _ => Tone::Neutral,
        };
        let badge = ui::badge(tone, &m.t(&format!("deployed.state.{state}")));
        match row["message"].as_str() {
            Some(why) => {
                let id = format!("why-{}", row["id"].as_str().unwrap_or_default());
                ui::hint(el("span").child(badge), why, &id)
            }
            None => badge,
        }
    }

    /// Opens the page of an app or a service that runs and has one.
    pub(super) fn open_button(&self, row: &Value) -> Html {
        let page = PinLinks::page(self.asked.origin(), &row["frontPort"]);
        match page.filter(|_| row["state"] == "running") {
            Some(address) => ui::link_button(&address, Variant::Ghost, Size::Sm)
                .text(&self.messages().t("install.open"))
                .into(),
            None => Html::new(),
        }
    }

    /// Asks before an app is removed, and says what stays.
    pub(super) fn remove_dialog(&self, release: &str) -> Html {
        let m = self.messages();
        let Some(app) = self
            .shelf
            .running()
            .iter()
            .find(|app| app["kind"] == "app" && app["id"] == release)
        else {
            return Html::new();
        };
        let account = app["runAs"].as_str().unwrap_or("notshared");
        let path = format!("/home/{account}/data/apps/{release}");
        let vars = [("name", Var::from(release)), ("path", Var::Text(path))];
        let inner = ui::dialog_header(
            "store-dialog",
            &m.tv("install.removeTitle", &vars),
            &m.tv("install.removeBody", &vars),
        )
        .with(self.footer(
            "remove-app",
            Variant::Destructive,
            &m.t("install.removeConfirm"),
        ));
        self.dialog_form("remove-app", release, inner)
    }

    /// A dialog that is a form of this page, which sends `field`.
    pub(super) fn dialog_form(&self, field: &str, value: &str, inner: Html) -> Html {
        let form = el("form")
            .attr("method", "post")
            .attr("action", &self.asked.view().href())
            .attr("data-testid", &format!("store-{field}-dialog"))
            .child(ui::hidden(field, value))
            .child(inner);
        ui::dialog("w-[min(34rem,calc(100vw-2rem))]", "store-dialog", form)
    }

    /// Cancel, which is the page without the dialog, and the one button.
    pub(super) fn footer(&self, testid: &str, look: Variant, words: &str) -> Html {
        ui::dialog_footer()
            .child(
                ui::link_button(&self.asked.view().href(), Variant::Ghost, Size::Md)
                    .text(&self.messages().t("store.cancel")),
            )
            .child(
                ui::button(look, Size::Md)
                    .attr("data-testid", &format!("store-{testid}-confirm"))
                    .text(words),
            )
            .into()
    }
}
