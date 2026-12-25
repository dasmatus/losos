//! What a box that cannot take a password yet waits for (readiness.tsx),
//! and the rules a password is held to (PasswordRules.tsx).

use super::{Choose, Waiting};
use crate::setup::password::{Length, Rule};
use alloc::format;
use losos_page::html::{el, El, Html};
use losos_page::icons;
use losos_page::setup_icons::SetupIcon;
use losos_page::ui;

impl Choose<'_> {
    pub(super) fn panel(&self, waiting: &Waiting) -> Html {
        let messages = self.messages;
        let title = messages.t("wizard.signin.waiting.title");
        let since = [("count", waiting.seconds.into())];
        let body = el("div")
            .attr("role", "status")
            .class("flex flex-col gap-2")
            .child(el("p").text(&messages.t("wizard.signin.waiting.body")))
            .child(
                waiting
                    .reason
                    .as_ref()
                    .map(|reason| Html::from(el("p").class("text-ink").text(reason))),
            )
            .child(
                el("p")
                    .class("flex items-center gap-2")
                    .child(ui::Spinner::spinner(18, &title, ""))
                    .text(&messages.tv("wizard.signin.waiting.since", &since))
                    .when(waiting.unreachable, |line| {
                        let words = messages.t("wizard.signin.waiting.unreachable");
                        line.child(el("span").text(&words))
                    }),
            );
        ui::alert("default", Some(icons::LOADING_03), Some(&title), body).into()
    }

    pub(super) fn rules(&self) -> El {
        let messages = self.messages;
        let mark = |met: bool| {
            let (state, glyph, word) = if met {
                ("met", icons::CHECKMARK_CIRCLE_02, "wizard.signin.rule.met")
            } else {
                (
                    "unmet",
                    SetupIcon::Circle.drawing(),
                    "wizard.signin.rule.unmet",
                )
            };
            el("span")
                .attr("data-when", state)
                .child(ui::icon(glyph, 20, ""))
                .child(el("span").class("sr-only").text(&messages.t(word)))
        };
        let count = [("count", (Length::MinChars as usize).into())];
        let more = el("span")
            .attr("role", "img")
            .attr("aria-label", &messages.t("ui.hint.more"))
            .attr("data-slot", "hint-mark")
            .class(
                "inline-flex size-4 shrink-0 items-center justify-center align-middle text-accent",
            )
            .child(ui::icon(SetupIcon::CircleQuestion.drawing(), 15, ""));
        el("ul")
            .attr("aria-label", &messages.t("wizard.signin.rules"))
            .attr("data-testid", "password-rules")
            .class("wizard-rules")
            .children(Rule::all().map(|rule| {
                let code = rule.code();
                el("li")
                    .attr("data-rule", code)
                    .class("flex items-center gap-2")
                    .child(mark(false))
                    .child(mark(true))
                    .text(&messages.tv(&format!("wizard.signin.rule.{code}"), &count))
            }))
            .child(el("li").child(ui::hint(
                more,
                &messages.t("wizard.signin.hint"),
                "setup-rules-hint",
            )))
    }
}
