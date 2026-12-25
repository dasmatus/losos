//! The report a problem makes, in a dialog: read it, add a note, send it
//! to the repository the box reports to, or stop a send.

use super::{sending_state, Reading};
use crate::view::Ctx;
use alloc::string::ToString;
use losos_page::html::{el, Html};
use losos_page::i18n::{Messages, Var};
use losos_page::ui::{self, Size, Variant};
use losos_states::State;

impl Reading {
    /// The dialog; `repository` is where a report is sent, when anywhere.
    pub(super) fn dialog(&self, ctx: &Ctx, repository: Option<&str>) -> Html {
        let m = ctx.m();
        let can_send = repository.is_some();
        let state = self.state();
        let title = self
            .report()
            .as_ref()
            .and_then(|r| r["title"].as_str())
            .map_or_else(|| m.t("problems.report.title"), str::to_string);
        let description = if can_send {
            m.tv(
                "problems.report.public",
                &[("repository", Var::from(repository.unwrap_or_default()))],
            )
        } else {
            m.t("problems.report.localOnly")
        };
        let body = self.report_body(m, can_send, state);
        let footer = self.footer(ctx, can_send, state);
        let mut inner = ui::dialog_header("problem-title", &title, &description);
        inner.push(body);
        inner.push(footer);
        ui::dialog("w-[min(46rem,calc(100vw-2rem))]", "problem-title", inner)
    }

    /// The id of the form that sends, which the note belongs to.
    fn send_form() -> &'static str {
        "f-problem-send"
    }

    /// The report itself, the note to send with it and how sending went.
    fn report_body(&self, messages: &Messages, can_send: bool, state: State) -> Html {
        let m = messages;
        let mut body = ui::dialog_body().class("flex flex-col gap-3");
        match self.report() {
            None => {
                body = body.child(
                    el("p")
                        .class("py-4 text-sm text-crit")
                        .attr("role", "alert")
                        .text(&m.t("problems.report.failed")),
                );
            }
            Some(report) => {
                body = body.child(
                    el("pre")
                        .class("max-h-[45vh] overflow-auto rounded-control border border-line bg-sunk p-3 font-mono text-[12px] leading-snug whitespace-pre-wrap break-words text-ink")
                        .attr("data-testid", "problem-report-body")
                        .attr("tabindex", "0")
                        .text(report["body"].as_str().unwrap_or_default()),
                );
                if can_send && state == State::Idle && report["problem"]["sent"].is_null() {
                    body = body.child(
                        el("label")
                            .attr("for", "f-problem-note")
                            .class("flex flex-col gap-1.5 text-[12.5px] text-muted")
                            .text(&m.t("problems.report.note"))
                            .child(
                                el("textarea")
                                    .id("f-problem-note")
                                    .attr("name", "note")
                                    .attr("form", Self::send_form())
                                    .attr("maxlength", "4000")
                                    .attr("placeholder", &m.t("problems.report.notePlaceholder"))
                                    .attr("data-slot", "textarea")
                                    .attr("data-testid", "problem-note")
                                    .class("min-h-[4.5rem] w-full min-w-0 resize-y rounded-control border border-line bg-surface px-3 py-2 text-sm leading-snug text-ink placeholder:text-faint focus-visible:border-accent focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-accent/35"),
                            ),
                    );
                }
                body = body.child(sending_state(m, state, self.sending()));
            }
        }
        body.into()
    }

    /// Close or stop, and send.
    fn footer(&self, ctx: &Ctx, can_send: bool, state: State) -> Html {
        let m = ctx.m();
        let mut footer = ui::dialog_footer();
        footer = if self.waiting() {
            footer.child(
                el("form")
                    .attr("method", "post")
                    .attr("action", ctx.here())
                    .child(
                        ui::button(Variant::Ghost, Size::Md)
                            .attr("type", "submit")
                            .attr("name", "cancel")
                            .attr("value", self.id())
                            .text(&m.t("problems.report.stop")),
                    ),
            )
        } else {
            footer.child(
                ui::link_button(ctx.here(), Variant::Ghost, Size::Md)
                    .text(&m.t("problems.report.close")),
            )
        };
        let digest = self.report().as_ref().and_then(|r| r["digest"].as_str());
        if can_send && self.report().is_some() && !self.waiting() && state != State::Sent {
            footer = footer.child(
                el("form")
                    .id(Self::send_form())
                    .attr("method", "post")
                    .attr("action", ctx.here())
                    .child(
                        el("input")
                            .attr("type", "hidden")
                            .attr("name", "digest")
                            .attr("value", digest.unwrap_or_default()),
                    )
                    .child(
                        ui::button(Variant::Primary, Size::Md)
                            .attr("type", "submit")
                            .attr("name", "send")
                            .attr("value", self.id())
                            .attr("data-testid", "problem-send")
                            .text(&m.t(if state == State::Idle {
                                "problems.report.send"
                            } else {
                                "problems.report.sendAgain"
                            })),
                    ),
            );
        }
        footer.into()
    }
}
