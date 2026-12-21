//! One problem on the pane: what failed, when, and what can be done.

use super::{sentence, when};
use crate::view::Ctx;
use losos_page::html::{el, Html};
use losos_page::i18n::Var;
use losos_page::ui::{self, Size, Tone, Variant};
use serde_json::Value;

/// A problem of `GET /api/problems`, drawn on the pane.
pub(super) struct ProblemRow<'a> {
    pub(super) ctx: &'a Ctx,
    pub(super) problem: &'a Value,
}

impl ProblemRow<'_> {
    pub(super) fn html(&self, can_send: bool) -> Html {
        let (ctx, p) = (self.ctx, self.problem);
        let m = &ctx.m;
        let id = p["id"].as_str().unwrap_or_default();
        let times = self.times();
        let documented = p["documented"].is_object().then_some(&p["documented"]);
        let action = self.action(documented, can_send);
        let dismiss = (p["dismissed"] != true).then(|| self.dismiss(id));
        let (tone, badge) = match p["kind"].as_str() {
            Some("crashed") => (Tone::Crit, "problems.badge.crashed"),
            Some("out-of-memory") => (Tone::Crit, "problems.badge.outOfMemory"),
            Some("stood-still") => (Tone::Warn, "problems.badge.stoodStill"),
            _ => (Tone::Warn, "problems.badge.failed"),
        };
        let lang = m.locale.code();
        let documented_badge = documented.map(|d| {
            let title = d["title"][lang]
                .as_str()
                .or_else(|| d["title"]["en"].as_str())
                .unwrap_or_default();
            ui::badge(
                Tone::Ok,
                &m.tv("problems.badge.documented", &[("title", Var::from(title))]),
            )
        });
        let sent: Option<Html> = p["sent"]["url"].as_str().map(|url| {
            el("a")
                .attr("href", url)
                .attr("target", "_blank")
                .attr("rel", "noopener noreferrer")
                .class("text-accent hover:underline")
                .text(&m.t(if p["sent"]["existing"] == true {
                    "problems.sentExisting"
                } else {
                    "problems.sent"
                }))
                .into()
        });
        ui::stack_row()
            .attr("data-testid", "problem")
            .attr("data-id", id)
            .attr("data-kind", p["kind"].as_str().unwrap_or_default())
            .class("gap-1.5")
            .child(
                el("div")
                    .class("flex items-start gap-3")
                    .child(
                        el("div")
                            .class("min-w-0 flex-1")
                            .child(
                                el("p")
                                    .class("text-sm leading-snug break-words text-ink")
                                    .text(&sentence(m, p)),
                            )
                            .child(
                                el("p")
                                    .class("text-[12.5px] leading-snug text-muted")
                                    .text(&times),
                            ),
                    )
                    .child(
                        el("div")
                            .class("flex shrink-0 items-center gap-1.5")
                            .child(action)
                            .child(dismiss),
                    ),
            )
            .child(
                el("div")
                    .class(
                        "flex flex-wrap items-center gap-1.5 text-[12.5px] leading-snug text-muted",
                    )
                    .child(ui::badge(tone, &m.t(badge)))
                    .child(documented_badge)
                    .child(sent),
            )
            .into()
    }

    /// When it happened: once, or how often between two times.
    fn times(&self) -> String {
        let count = self.problem["count"].as_u64().unwrap_or(1);
        let first = self.problem["first"].as_u64().unwrap_or(0);
        let last = self.problem["last"].as_u64().unwrap_or(0);
        if count > 1 {
            self.ctx.m.tv(
                "problems.times",
                &[
                    ("count", Var::from(count)),
                    ("first", Var::from(when(first))),
                    ("last", Var::from(when(last))),
                ],
            )
        } else {
            when(last)
        }
    }

    /// What to do about it: the handbook's page, or the report.
    fn action(&self, documented: Option<&Value>, can_send: bool) -> Html {
        let id = self.problem["id"].as_str().unwrap_or_default();
        match documented {
            Some(d) => ui::link_button(
                &format!("/handbook/{}/", d["page"].as_str().unwrap_or_default()),
                Variant::Secondary,
                Size::Sm,
            )
            .attr("target", "_blank")
            .attr("rel", "noopener noreferrer")
            .attr("data-testid", "problem-documented")
            .text(&self.ctx.m.t("problems.whatToDo"))
            .into(),
            None => ui::link_button(
                &format!("{}?read={id}", self.ctx.here),
                Variant::Secondary,
                Size::Sm,
            )
            .attr("data-testid", "problem-read")
            .text(
                &self.ctx.m.t(if can_send && self.problem["sent"].is_null() {
                    "problems.readAndSend"
                } else {
                    "problems.read"
                }),
            )
            .into(),
        }
    }

    /// The form that puts it away.
    fn dismiss(&self, id: &str) -> Html {
        el("form")
            .attr("method", "post")
            .attr("action", &self.ctx.here)
            .child(
                ui::button(Variant::Ghost, Size::Sm)
                    .attr("type", "submit")
                    .attr("name", "dismiss")
                    .attr("value", id)
                    .text(&self.ctx.m.t("problems.dismiss")),
            )
            .into()
    }
}
