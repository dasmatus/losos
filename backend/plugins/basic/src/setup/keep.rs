//! Steps 3 and 4: keep the spare key (screens/wizard/StepKey.tsx), and the
//! passkey, which no browser makes without a script
//! (StepPasskey.tsx's "A passkey can wait").

use super::long_date::LongDate;
use super::parts::Parts;
use super::progress::Step;
use alloc::format;
use losos_page::html::{el, El, Html};
use losos_page::i18n::Messages;
use losos_page::icons;
use losos_page::setup_icons::SetupIcon;
use losos_page::ui;

#[derive(losos_fields::Fields)]
#[fields(build)]
pub(crate) struct Keep<'a> {
    messages: &'a Messages,
    back: Option<Step>,
    forward: Step,
}

impl Keep<'_> {
    fn nav(&self, between: Option<Html>) -> El {
        Parts::actions()
            .child(self.back.map(|to| Parts::back(self.messages, to)))
            .child(between)
            .child(Parts::forward(self.messages, self.forward))
    }

    /// The key once, with its sheet for the printer.
    pub(crate) fn key(&self, key: &str, account: Option<&str>, name: &str, now: u64) -> Html {
        let messages = self.messages;
        let line = el("div")
            .class("wizard-line")
            .child(Parts::strip("default", key).attr("data-private", ""))
            .child(Parts::tell(
                SetupIcon::Copy.drawing(),
                &messages.t("wizard.signin.key.copy"),
                &messages.t("basic.setup.copyKey"),
            ));
        let print = Parts::tell(
            SetupIcon::Printer.drawing(),
            &messages.t("wizard.signin.key.print"),
            &messages.t("basic.setup.print"),
        );
        let account = account.map(|account| {
            Html::from(Parts::readout(
                &messages.t("wizard.signin.done.name"),
                Parts::value("text-[16px]", account),
            ))
        });
        Parts::head(
            &messages.t("wizard.steps.key"),
            Some(&messages.t("wizard.signin.key.body")),
        )
        .with(
            el("div")
                .class("wizard-ask")
                .child(Parts::readout(&messages.t("wizard.signin.key.label"), line))
                .child(account)
                .child(self.nav(Some(print))),
        )
        .with(self.sheet(key, name, now))
    }

    /// What is printed in place of the page (wizard.css).
    fn sheet(&self, key: &str, name: &str, now: u64) -> El {
        let messages = self.messages;
        let day = LongDate::of_seconds(now).text(messages.locale());
        let words = |part: &str| messages.t(&format!("wizard.signin.key.{part}"));
        el("section")
            .class("wizard-print-sheet hidden print:block")
            .child(
                el("h1")
                    .class("text-lg font-semibold")
                    .text(&messages.tv("wizard.signin.key.sheetTitle", &[("name", name.into())])),
            )
            .child(
                el("p")
                    .class("mt-1 text-sm")
                    .text(&messages.tv("wizard.signin.key.sheetPrinted", &[("date", day.into())])),
            )
            .child(el("p").class("numeric mt-6 text-xl break-all").text(key))
            .child(
                el("p")
                    .class("mt-6 max-w-prose text-sm leading-relaxed")
                    .text(&words("sheetBody")),
            )
            .child(
                el("p")
                    .class("mt-4 flex items-center gap-2 text-sm")
                    .child(ui::icon(icons::KEY_01, 16, ""))
                    .text(&words("sheetKey")),
            )
    }

    pub(crate) fn passkey(&self, http: bool) -> Html {
        let why = if http {
            "wizard.passkey.needsHttps"
        } else {
            "basic.setup.passkey"
        };
        Parts::head(
            &self.messages.t("wizard.passkey.later"),
            Some(&self.messages.t(why)),
        )
        .with(el("div").class("wizard-ask").child(self.nav(None)))
    }
}
