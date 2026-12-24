//! screens/settings/pane-look.tsx without script: the swatches of the
//! backgrounds, the person's own picture when there is one, and the veil.

use alloc::string::{String, ToString};
use alloc::{format, vec, vec::Vec};
use losos_page::html::{el, Html};
use losos_page::i18n::{Messages, Var};
use losos_page::ui::{self, Size, Variant};
use serde_json::Value;

/// `GET /api/look`, as the pane reads it.
pub(super) struct LookPane<'a> {
    messages: &'a Messages,
    look: &'a Value,
    /// Whose background it is: the person's own, or the box's.
    personal: bool,
    /// `none`, `shipped` or `upload`.
    kind: &'a str,
}

impl<'a> LookPane<'a> {
    pub(super) fn of(messages: &'a Messages, look: &'a Value) -> Self {
        LookPane {
            messages,
            look,
            personal: look["personal"].as_bool().unwrap_or(true),
            kind: look["background"]["kind"].as_str().unwrap_or("none"),
        }
    }

    pub(super) fn title(&self) -> String {
        self.messages.t(if self.personal {
            "look.background.groupMine"
        } else {
            "look.background.group"
        })
    }

    pub(super) fn caption(&self) -> String {
        self.messages.tv(
            if self.personal {
                "look.background.caption"
            } else {
                "look.background.captionBox"
            },
            &[("mb", Var::Number(8))],
        )
    }

    /// One background to pick: a button of the form, `on` when it is the
    /// one picked.
    fn swatch(value: &str, label: &str, on: bool, picture: Html) -> Html {
        el("button")
            .attr("type", "submit")
            .attr("name", "background")
            .attr("value", value)
            .attr("role", "radio")
            .attr("aria-checked", if on { "true" } else { "false" })
            .class("group flex flex-col gap-1.5 rounded-card text-left focus-visible:ring-2 focus-visible:ring-accent/40 focus-visible:outline-none")
            .child(
                el("span")
                    .class("block aspect-[16/10] w-full overflow-hidden rounded-control border")
                    .class(if on {
                        "border-accent ring-2 ring-accent/40"
                    } else {
                        "border-line group-hover:border-muted/60"
                    })
                    .child(picture),
            )
            .child(
                el("span")
                    .class("text-[12.5px] leading-snug")
                    .class(if on { "text-ink" } else { "text-muted" })
                    .text(label),
            )
            .into()
    }

    /// Plain, every picture the box ships, and an uploaded one, kept.
    pub(super) fn grid(&self, title: &str) -> Html {
        let (m, look, kind) = (self.messages, self.look, self.kind);
        let current = look["background"]["name"].as_str().unwrap_or_default();
        let shipped: Vec<&str> = look["shipped"].as_array().map_or_else(
            || vec!["tide", "grid", "dusk", "pixels"],
            |a| a.iter().filter_map(Value::as_str).collect(),
        );
        let mut grid = el("div")
            .attr("role", "radiogroup")
            .attr("aria-label", title)
            .class("grid grid-cols-2 gap-2.5 sm:grid-cols-3 md:grid-cols-5")
            .child(Self::swatch(
                "none",
                &m.t("look.background.none"),
                kind == "none",
                el("div").class("size-full bg-ground").into(),
            ));
        for name in &shipped {
            if !name.bytes().all(|b| b.is_ascii_lowercase()) {
                continue;
            }
            let key = format!("look.background.{name}");
            let label = m.t(&key);
            let label = if label == key {
                (*name).to_string()
            } else {
                label
            };
            grid = grid.child(Self::swatch(
                name,
                &label,
                kind == "shipped" && current == *name,
                el("img")
                    .attr("src", &format!("/backgrounds/{name}.svg"))
                    .attr("alt", "")
                    .class("size-full object-cover")
                    .into(),
            ));
        }
        if kind == "upload" {
            if let Some(url) = look["background"]["url"].as_str() {
                grid = grid.child(
                    el("div")
                        .attr("role", "radio")
                        .attr("aria-checked", "true")
                        .class("flex flex-col gap-1.5")
                        .child(
                            el("span")
                                .class("block aspect-[16/10] w-full overflow-hidden rounded-control border border-accent ring-2 ring-accent/40")
                                .child(el("img").attr("src", url).attr("alt", "").class("size-full object-cover")),
                        )
                        .child(
                            el("span")
                                .class("text-[12.5px] leading-snug text-ink")
                                .text(&m.t("look.background.own")),
                        ),
                );
            }
        }
        grid.into()
    }

    /// The veil over the background, a form of its own; off with no
    /// background.
    pub(super) fn veil_form(&self, here: &str) -> Html {
        let (m, look, kind) = (self.messages, self.look, self.kind);
        let veil = look["veil"].as_u64().unwrap_or(60);
        let (low, high) = (
            look["limits"]["veil"]["min"].as_u64().unwrap_or(20),
            look["limits"]["veil"]["max"].as_u64().unwrap_or(90),
        );
        el("form")
            .attr("method", "post")
            .attr("action", here)
            .class("contents")
            .child(
                ui::row()
                    .child(ui::row_text_hint(
                        &m.t("look.veil.title"),
                        &m.t("look.veil.detail"),
                        Some("f-veil"),
                    ))
                    .child(
                        el("div")
                            .class("flex shrink-0 items-center gap-3")
                            .child(
                                el("input")
                                    .attr("id", "f-veil")
                                    .attr("type", "range")
                                    .attr("name", "veil")
                                    .attr("min", &low.to_string())
                                    .attr("max", &high.to_string())
                                    .attr("step", "5")
                                    .attr("value", &veil.to_string())
                                    .attr_opt("disabled", (kind == "none").then_some(""))
                                    .class("w-32 accent-accent"),
                            )
                            .child(
                                ui::button(Variant::Secondary, Size::Sm)
                                    .attr_opt("disabled", (kind == "none").then_some(""))
                                    .text(&m.t("basic.look.saveVeil")),
                            ),
                    ),
            )
            .into()
    }
}
