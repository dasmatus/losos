//! The two dialogs of the Sharing page: one shares a config of this box,
//! the other shows what a share holds and the address to hand over.

use super::moment::Expiry;
use super::moment::Moment;
use super::Store;
use alloc::string::{String, ToString};
use alloc::{format, vec};
use losos_page::html::{el, Html};
use losos_page::ui::{self, Size, Variant};
use serde_json::Value;

impl Store<'_> {
    /// What to share, how it travels, and what each way needs.
    pub(super) fn share_dialog(&self) -> Html {
        let m = self.messages();
        let configs = self.configs();
        let title = m.t("storeSharing.shareTitle");
        if configs.is_empty() {
            let inner = ui::dialog_header(
                "store-dialog",
                &title,
                &m.t("storeSharing.config.emptyBody"),
            )
            .with(self.close());
            return ui::dialog("w-[min(34rem,calc(100vw-2rem))]", "store-dialog", inner);
        }
        let ways = ["link", "repos"].map(|mode| {
            let words = m.t(&format!("storeSharing.mode.{mode}"));
            (mode.to_string(), words)
        });
        let ends = Expiry::every().map(|expiry| {
            let words = m.t(&format!("storeSharing.expiry.{}", expiry.id()));
            (expiry.id().to_string(), words)
        });
        let pick = |id: &str, label: &str, options: &[(String, String)], first: &str| {
            ui::field()
                .child(ui::field_label(&format!("store-{id}"), &m.t(label)))
                .child(ui::native_select(
                    &format!("store-{id}"),
                    id,
                    options,
                    first,
                ))
        };
        let repo = ui::field()
            .child(ui::field_label(
                "store-repo",
                &m.t("storeSharing.repo.label"),
            ))
            .child(
                ui::input("store-repo", "repo", "")
                    .attr("placeholder", &m.t("storeSharing.repo.placeholder"))
                    .attr("title", &m.t("storeSharing.repo.hint")),
            );
        let fields = ui::dialog_body()
            .class("flex flex-col gap-4")
            .child(pick("config", "storeSharing.config.label", &configs, ""))
            .child(pick("mode", "storeSharing.mode.label", &ways, "link"))
            .child(pick("expiry", "storeSharing.expiry.label", &ends, "week"))
            .child(repo);
        let inner = ui::dialog_header("store-dialog", &title, &m.t("storeSharing.mode.linkDetail"))
            .with(fields)
            .with(self.footer("share", Variant::Primary, &m.t("storeSharing.create")));
        self.dialog_form("share", "1", inner)
    }

    /// Asks for a share, or shows the one that was read.
    pub(super) fn open_dialog(&self) -> Html {
        let m = self.messages();
        if let Some(share) = self.shelf.opened() {
            let inner = ui::dialog_header(
                "store-dialog",
                &m.t("storeSharing.import.previewTitle"),
                share["item"]["summary"].as_str().unwrap_or_default(),
            )
            .with(self.facts(share))
            .with(self.close());
            return ui::dialog("w-[min(34rem,calc(100vw-2rem))]", "store-dialog", inner);
        }
        let typed = self.asked.open().as_deref().unwrap_or_default();
        let wrong = (!typed.is_empty()).then(|| {
            let why = if self.asked.token().is_some() {
                "storeSharing.import.failed"
            } else {
                "storeSharing.import.invalid"
            };
            ui::field_error("store-open-error", &m.t(why))
        });
        let field = ui::field()
            .child(ui::field_label(
                "store-open",
                &m.t("storeSharing.import.label"),
            ))
            .child(ui::input("store-open", "open", typed).attr("required", ""))
            .child(wrong);
        let form = el("form")
            .attr("method", "get")
            .attr("action", &losos_page::shell::href("/apps"))
            .child(ui::hidden("view", self.asked.view().id()))
            .child(ui::dialog_header(
                "store-dialog",
                &m.t("storeSharing.open"),
                &m.t("storeSharing.import.caption"),
            ))
            .child(ui::dialog_body().child(field))
            .child(self.footer("open", Variant::Primary, &m.t("storeSharing.import.read")));
        ui::dialog("w-[min(34rem,calc(100vw-2rem))]", "store-dialog", form)
    }

    /// What one share holds and how it travels.
    fn facts(&self, share: &Value) -> Html {
        let m = self.messages();
        let created = share["createdAt"].as_str().unwrap_or_default();
        let mut facts = vec![
            (
                m.t("storeSharing.config.label"),
                share["item"]["name"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string(),
            ),
            (
                m.t("storeSharing.col.created"),
                Moment::day(created).to_string(),
            ),
        ];
        if share["mode"] != "repos" {
            facts.push((m.t("storeSharing.col.expires"), self.expires(share)));
        }
        let rows = facts.into_iter().flat_map(|(name, value)| {
            [
                el("dt").class("text-muted").text(&name),
                el("dd").class("min-w-0 text-ink").text(&value),
            ]
        });
        ui::dialog_body()
            .class("flex flex-col gap-4")
            .attr("data-testid", "store-share-facts")
            .child(
                el("dl")
                    .class("grid grid-cols-[auto_minmax(0,1fr)] items-center gap-x-6 gap-y-2.5 text-[13px]")
                    .children(rows),
            )
            .child(
                ui::field()
                    .child(ui::field_label("store-share-value", &self.through(share)))
                    .child(
                        ui::input("store-share-value", "address", &self.handed_out(share))
                            .attr("readonly", "")
                            .class("font-mono"),
                    ),
            )
            .into()
    }

    /// The one way out of a dialog that only shows something.
    fn close(&self) -> Html {
        ui::dialog_footer()
            .child(
                ui::link_button(&self.asked.view().href(), Variant::Primary, Size::Md)
                    .text(&self.messages().t("store.close")),
            )
            .into()
    }
}
