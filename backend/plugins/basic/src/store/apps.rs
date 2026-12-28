//! The Store's own page: the apps that run on the box, with the question
//! that comes before removing one, and what else there is for it.

use super::Store;
use alloc::format;
use alloc::string::{String, ToString};
use losos_page::html::{el, El, Html};
use losos_page::i18n::Var;
use losos_page::store_view::StoreView;
use losos_page::table::Table;
use losos_page::ui::{self, Size, Tone, Variant};
use serde_json::Value;

impl Store<'_> {
    pub(super) fn landing(&self) -> Html {
        let m = self.messages();
        let mut out = Html::new();
        if !self.shelf.apps().is_empty() {
            out.push(Self::section(
                &m.t("install.installed"),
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
        for app in self.shelf.apps() {
            table.push(self.app(app));
        }
        table.drawn("box-apps")
    }

    fn app(&self, app: &Value) -> El {
        let m = self.messages();
        let text = |key: &str| app[key].as_str();
        let release = text("release").unwrap_or_default();
        let phase = text("phase").unwrap_or_default();
        let tone = match phase {
            "running" => Tone::Ok,
            "failed" => Tone::Crit,
            _ => Tone::Neutral,
        };
        let more = match phase {
            "failed" => text("message").map(str::to_string),
            "running" if app["appPort"].is_null() => Some(m.t("install.noPort")),
            _ => None,
        };
        let mut buttons = Html::new();
        if let Some(address) = self.address(app) {
            buttons.push(
                ui::link_button(&address, Variant::Ghost, Size::Sm).text(&m.t("install.open")),
            );
        }
        if !matches!(phase, "installing" | "removing") {
            buttons.push(
                ui::link_button(&self.with("remove", release), Variant::Ghost, Size::Sm)
                    .attr("data-testid", "box-app-remove")
                    .text(&m.t("install.remove")),
            );
        }
        Table::row()
            .attr("data-testid", "box-app")
            .attr("data-release", release)
            .child(
                Table::cell("w-full max-w-56 truncate font-medium text-ink max-sm:max-w-32")
                    .text(text("title").unwrap_or(release)),
            )
            .child(
                Table::cell("")
                    .attr_opt("title", more.as_deref())
                    .child(ui::badge(tone, &m.t(&format!("install.phase.{phase}")))),
            )
            .child(Table::cell("text-muted max-md:hidden").text(text("runAs").unwrap_or_default()))
            .child(Table::actions(buttons))
    }

    /// Where a running app answers: its port, on the name the browser
    /// reached the box by.
    fn address(&self, app: &Value) -> Option<String> {
        if app["phase"] != "running" || app["appPort"].is_null() {
            return None;
        }
        let port = app["frontPort"].as_u64()?;
        let host = self.asked.origin().split("://").nth(1)?;
        let name = match host.rsplit_once(':') {
            Some((name, digits)) if digits.bytes().all(|byte| byte.is_ascii_digit()) => name,
            _ => host,
        };
        (!name.is_empty()).then(|| format!("http://{name}:{port}/"))
    }

    /// Asks before an app is removed, and says what stays.
    pub(super) fn remove_dialog(&self, release: &str) -> Html {
        let m = self.messages();
        let Some(app) = self
            .shelf
            .apps()
            .iter()
            .find(|app| app["release"] == release)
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
