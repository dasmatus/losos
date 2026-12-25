//! The fold under the trust step's paragraphs (TrustDetails.tsx).

use super::Trust;
use crate::setup::long_date::LongDate;
use alloc::format;
use losos_page::html::{el, El};
use losos_page::icons;
use losos_page::ui;

impl Trust<'_> {
    pub(super) fn details(&self) -> El {
        let messages = self.messages;
        let (name, fqdn) = (self.facts.name(), self.facts.fqdn());
        let named = |key: &str, slot: &str, value: &str| {
            let words = messages.tv(&format!("wizard.trust.{key}"), &[(slot, value.into())]);
            el("p").text(&words)
        };
        let mut body = el("div")
            .class("flex max-w-prose flex-col gap-2 pb-1")
            .child(named("fingerprintBody", "name", name))
            .child(el("p").text(&messages.t("wizard.trust.where")))
            .child(named("unencrypted.body", "fqdn", fqdn));
        if let Some(day) = LongDate::of_iso(self.certificate.expires()) {
            body = body.child(named("validUntil", "date", &day.text(messages.locale())));
        }
        el("details")
            .class("group/fold text-[15px] leading-relaxed text-ink")
            .child(
                el("summary")
                    .class("list-none [&::-webkit-details-marker]:hidden flex min-h-11 w-fit cursor-pointer items-center gap-2 font-semibold")
                    .child(ui::icon(
                        icons::ARROW_DOWN_01,
                        18,
                        "-rotate-90 transition-transform group-open/fold:rotate-0",
                    ))
                    .text(&messages.t("wizard.trust.more")),
            )
            .child(body)
    }
}
