//! The Overview's own parts: its header, the tiles of the apps and what
//! the box lends.

use super::{bytes, stagger, Overview, Tile};
use crate::format::ToFloat;
use alloc::{format, vec::Vec};
use losos_page::html::{el, Html};
use losos_page::i18n::Messages;
use losos_page::{icons, ui};
use losos_states::State;

impl Overview {
    /// The box's name and that it answers.
    pub(super) fn header(&self, messages: &Messages) -> Html {
        let m = messages;
        el("header")
            .class("flex flex-wrap items-center gap-x-4 gap-y-2 animate-fade-in lg:col-span-2")
            .child(
                el("div")
                    .class("min-w-0 flex-1")
                    .child(el("h1").class("numeric truncate text-[19px] leading-tight font-semibold text-ink").text(&self.host_name))
                    .child(
                        el("p").class("mt-0.5 flex flex-wrap items-center gap-x-2 gap-y-0.5 text-[12.5px] text-muted").child(
                            el("span")
                                .class("inline-flex items-center gap-1.5")
                                .child(ui::dot("ok"))
                                .text(&m.t("home.header.answering")),
                        ),
                    ),
            )
            .into()
    }

    /// The tiles (lib/apps.ts's CATALOGUE) with what the box reported.
    pub(super) fn tiles<'a>(&self, messages: &Messages, settings_href: &'a str) -> Vec<Tile<'a>> {
        let m = messages;
        let usage = self.storage.as_ref().and_then(|s| {
            Some((
                bytes(s, "usedBytes")?,
                bytes(s, "totalBytes").filter(|t| *t > 0)?,
            ))
        });
        let files_note = usage.and_then(|(used, total)| {
            let ratio = used.to_float() / total.to_float();
            if ratio >= 0.95 {
                Some(("crit", m.t("home.attention.outOfRoom")))
            } else if ratio >= 0.9 {
                Some(("warn", m.t("home.attention.almostFull")))
            } else {
                None
            }
        });
        let settings_note = match self.status.state() {
            State::Building => Some(("pending", m.t("home.applying.short"))),
            State::Failed => Some(("crit", m.t("home.attention.changeFailed"))),
            _ => None,
        };
        let mut tiles: Vec<Tile<'_>> = Vec::new();
        if self.files {
            tiles.push((
                "files",
                icons::FOLDER_01,
                "/cloud/files",
                m.t("apps.files.name"),
                files_note,
            ));
            tiles.push((
                "photos",
                icons::IMAGE_02,
                "/cloud/photos",
                m.t("apps.photos.name"),
                None,
            ));
        }
        if self.code {
            tiles.push((
                "code",
                icons::GIT_BRANCH,
                "/repos/",
                m.t("apps.code.name"),
                None,
            ));
            tiles.push((
                "issues",
                icons::TASK_DONE_01,
                "/repos/issues",
                m.t("apps.issues.name"),
                None,
            ));
        }
        tiles.push((
            "settings",
            icons::SETTINGS_01,
            settings_href,
            m.t("apps.settings.name"),
            settings_note,
        ));
        tiles
    }

    /// The grid of tiles, each with its note.
    pub(super) fn grid(messages: &Messages, tiles: &[Tile<'_>]) -> Html {
        let m = messages;
        el("ul")
            .attr("aria-label", &m.t("home.grid.label"))
            .class("grid list-none grid-cols-[repeat(auto-fill,minmax(78px,1fr))] m-0 gap-x-1 gap-y-4 p-0")
            .children(tiles.iter().enumerate().map(|(n, (id, glyph, href, name, note))| {
                let mut mark = el("span")
                    .class("relative inline-flex")
                    .child(
                        el("span")
                            .class("flex size-[50px] items-center justify-center rounded-card border border-line bg-sunk text-muted transition-[color,background-color,border-color] duration-150 group-hover:border-accent/45 group-hover:bg-accent-wash group-hover:text-accent group-focus-visible:border-accent/45 group-focus-visible:text-accent group-active:translate-y-px")
                            .child(ui::icon(glyph, 24, "")),
                    );
                if let Some((level, _)) = note {
                    mark = mark.child(
                        el("span")
                            .attr("aria-hidden", "true")
                            .class("inline-block shrink-0 rounded-full absolute -top-1 -right-1 size-2.5 ring-2 ring-surface")
                            .class(match *level {
                                "crit" => "bg-crit",
                                "warn" => "bg-warn",
                                _ => "bg-faint animate-breathe",
                            }),
                    );
                }
                el("li")
                    .attr("data-app", id)
                    .class("group/tile relative animate-rise")
                    .class(stagger(n))
                    .child(
                        el("a")
                            .attr("href", href)
                            .attr("title", &m.t(&format!("apps.{id}.note")))
                            .class("group flex flex-col items-center gap-2 rounded-card px-1 py-2 no-underline outline-offset-4")
                            .child(mark)
                            .child(el("span").class("block w-full truncate text-center text-[12.5px] leading-tight font-medium text-ink").text(name))
                            .child(note.as_ref().map(|(level, text)| {
                                Html::from(
                                    el("span")
                                        .class("block w-full truncate text-center text-[11px] leading-tight")
                                        .class(match *level {
                                            "crit" => "text-crit",
                                            "warn" => "text-warn",
                                            _ => "text-muted",
                                        })
                                        .text(text),
                                )
                            })),
                    )
            }))
            .into()
    }

    /// What the box lends: nothing, waiting for the mesh, or lent.
    pub(super) fn lending(&self) -> &'static str {
        let sharing = self
            .settings
            .as_ref()
            .is_some_and(|s| s["sharingMyStorage"].as_bool() == Some(true));
        let joined = self
            .settings
            .as_ref()
            .is_some_and(|s| s["clusterEnable"].as_bool() == Some(true));
        match (sharing, joined) {
            (false, _) => "off",
            (true, false) => "waiting",
            (true, true) => "lent",
        }
    }
}
