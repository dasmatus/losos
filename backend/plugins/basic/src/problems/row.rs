//! One problem on the pane: what failed, when, and what can be done.

use super::{sentence, when};
use crate::view::Ctx;
use alloc::{format, string::String};
use losos_page::html::{el, Html};
use losos_page::i18n::Var;
use losos_page::ui::{self, Size, Tone, Variant};
use serde_json::Value;

/// A problem of `GET /api/problems`, drawn on the pane.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(super) struct ProblemRow<'a> {
    ctx: &'a Ctx,
    problem: &'a Value,
}

impl ProblemRow<'_> {
    pub(super) fn html(&self, can_send: bool) -> Html {
        let (ctx, p) = (self.ctx, self.problem);
        let m = ctx.m();
        let id = p["id"].as_str().unwrap_or_default();
        let times = self.times();
        let documented = p["documented"].is_object().then_some(&p["documented"]);
        let read = documented.is_none().then(|| self.read(id, can_send));
        let dismiss = (p["dismissed"] != true).then(|| self.dismiss(id));
        let label = documented.map_or_else(|| self.kind(), |page| self.solution(page));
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
                            .child(read)
                            .child(dismiss),
                    ),
            )
            .child(
                el("div")
                    .class(
                        "flex flex-wrap items-center gap-1.5 text-[12.5px] leading-snug text-muted",
                    )
                    .child(label)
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
            self.ctx.m().tv(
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

    /// What kind of problem it is, for one the handbook does not explain.
    fn kind(&self) -> Html {
        let (tone, badge) = match self.problem["kind"].as_str() {
            Some("crashed") => (Tone::Crit, "problems.badge.crashed"),
            Some("out-of-memory") => (Tone::Crit, "problems.badge.outOfMemory"),
            _ => (Tone::Warn, "problems.badge.failed"),
        };
        ui::badge(tone, &self.ctx.m().t(badge))
    }

    /// The handbook page that solves it, as the row's one label.
    fn solution(&self, documented: &Value) -> Html {
        let m = self.ctx.m();
        let title = documented["title"][m.locale().code()]
            .as_str()
            .or_else(|| documented["title"]["en"].as_str())
            .unwrap_or_default();
        let page = documented["page"].as_str().unwrap_or_default();
        el("a")
            .attr("href", &format!("/handbook/{page}/"))
            .attr("target", "_blank")
            .attr("rel", "noopener noreferrer")
            .attr("data-testid", "problem-documented")
            .class("rounded-full hover:underline")
            .child(ui::badge(
                Tone::Ok,
                &m.tv("problems.badge.documented", &[("title", Var::from(title))]),
            ))
            .into()
    }

    /// Opens the report.
    fn read(&self, id: &str, can_send: bool) -> Html {
        let text = if can_send && self.problem["sent"].is_null() {
            "problems.readAndSend"
        } else {
            "problems.read"
        };
        ui::link_button(
            &format!("{}?read={id}", self.ctx.here()),
            Variant::Secondary,
            Size::Sm,
        )
        .attr("data-testid", "problem-read")
        .text(&self.ctx.m().t(text))
        .into()
    }

    /// The form that puts it away.
    fn dismiss(&self, id: &str) -> Html {
        el("form")
            .attr("method", "post")
            .attr("action", self.ctx.here())
            .child(
                ui::button(Variant::Ghost, Size::Sm)
                    .attr("type", "submit")
                    .attr("name", "dismiss")
                    .attr("value", id)
                    .text(&self.ctx.m().t("problems.dismiss")),
            )
            .into()
    }
}
