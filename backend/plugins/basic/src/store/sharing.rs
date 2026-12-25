//! The configs this box shares, in a table. An administrator shares one
//! and takes it back; anyone may open a share they were handed.

use super::moment::Moment;
use super::Store;
use alloc::string::{String, ToString};
use alloc::{format, vec::Vec};
use losos_page::html::{El, Html};
use losos_page::table::Table;
use losos_page::ui::{self, Size, Variant};
use serde_json::Value;

impl Store<'_> {
    /// The page's two buttons, at the right of its title.
    pub(super) fn sharing_buttons(&self) -> Html {
        let m = self.messages();
        let mut out = Html::from(
            ui::link_button(&self.with("open", ""), Variant::Secondary, Size::Sm)
                .attr("data-testid", "store-share-open")
                .class("ml-auto")
                .text(&m.t("storeSharing.open")),
        );
        if self.ctx.me().admin() {
            out.push(
                ui::link_button(&self.with("share", "1"), Variant::Primary, Size::Sm)
                    .attr("data-testid", "store-share-new")
                    .text(&m.t("storeSharing.shareTitle")),
            );
        }
        out
    }

    pub(super) fn sharing(&self) -> Html {
        let m = self.messages();
        let Some(shares) = self.shelf.shares() else {
            return self.retry("crit", &m.t("storeSharing.list.failed"));
        };
        if shares.is_empty() {
            return Self::nothing(&m.t("storeSharing.list.emptyTitle"));
        }
        let mut table = Table::of(&[
            (&m.t("store.col.name"), ""),
            (&m.t("storeSharing.col.through"), "max-sm:hidden"),
            (&m.t("storeSharing.col.created"), "max-md:hidden"),
            (&m.t("storeSharing.col.expires"), "max-md:hidden"),
        ])
        .with_actions(&m.t("store.col.actions"));
        for share in shares {
            table.push(self.share(share));
        }
        table.drawn("store-shares")
    }

    fn share(&self, share: &Value) -> El {
        let m = self.messages();
        let text = |key: &str| share[key].as_str().unwrap_or_default();
        let name = share["item"]["name"].as_str().unwrap_or_default();
        let mut buttons = Html::from(
            ui::link_button(&self.with("open", text("token")), Variant::Ghost, Size::Sm)
                .text(&m.t("install.open")),
        );
        if self.ctx.me().admin() {
            let words = m.t("storeSharing.revoke");
            buttons.push(self.form(
                "unshare",
                text("token"),
                Variant::Ghost,
                "storeSharing.revoke",
                &format!("{words}: {name}"),
            ));
        }
        Table::row()
            .attr("data-testid", "store-share")
            .child(Table::cell("w-full max-w-56 truncate font-medium text-ink").text(name))
            .child(Table::cell("text-muted max-sm:hidden").text(&self.through(share)))
            .child(Table::cell("text-muted max-md:hidden").text(Moment::day(text("createdAt"))))
            .child(Table::cell("text-muted max-md:hidden").text(&self.expires(share)))
            .child(Table::actions(buttons))
    }

    /// How a share travels, in the reader's words.
    pub(super) fn through(&self, share: &Value) -> String {
        self.messages().t(if share["mode"] == "repos" {
            "storeSharing.mode.repos"
        } else {
            "storeSharing.mode.link"
        })
    }

    pub(super) fn expires(&self, share: &Value) -> String {
        share["expiresAt"].as_str().map_or_else(
            || self.messages().t("storeSharing.expiry.never"),
            |iso| Moment::day(iso).to_string(),
        )
    }

    /// The address a share hands out: the box's own link, whole, or the
    /// repository.
    pub(super) fn handed_out(&self, share: &Value) -> String {
        if share["mode"] == "repos" {
            return share["repoUrl"].as_str().unwrap_or_default().to_string();
        }
        let link = share["url"].as_str().map_or_else(
            || format!("/share/{}", share["token"].as_str().unwrap_or_default()),
            str::to_string,
        );
        if link.starts_with('/') {
            format!("{}{link}", self.asked.origin())
        } else {
            link
        }
    }

    /// What there is to share, as (id, name): the assistants, skills and
    /// areas of the box's Tag settings.
    pub(super) fn configs(&self) -> Vec<(String, String)> {
        let tag = self.shelf.tag();
        let rows = |key: &str| tag[key].as_array().into_iter().flatten();
        let named = |kind: &str, group: &str, entry: &Value| {
            let slug = entry["slug"].as_str()?;
            let name = entry["display"]
                .as_str()
                .filter(|name| !name.trim().is_empty())
                .unwrap_or(slug);
            let group = self.messages().t(group);
            Some((format!("tag-{kind}:{slug}"), format!("{group} · {name}")))
        };
        let areas = rows("areas").filter_map(|area| {
            let (kind, place) = (area["kind"].as_str()?, area["ref"].as_str()?);
            let id = format!("tag-area:{kind}:{place}");
            Some((id, format!("{kind} · {place}")))
        });
        rows("assistants")
            .filter_map(|entry| named("assistant", "storeSharing.filter.assistant", entry))
            .chain(
                rows("skills")
                    .filter_map(|entry| named("skill", "storeSharing.filter.skill", entry)),
            )
            .chain(areas)
            .collect()
    }
}
