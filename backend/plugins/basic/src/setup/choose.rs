//! Step 2, one password for everything (screens/wizard/StepPassword.tsx,
//! PasswordFields.tsx, PasswordRules.tsx and readiness.tsx). What a script
//! does as the owner types, basic-setup.css does from the fields' own state:
//! the button wakes and the rules tick.

use alloc::string::String;

mod panel;

use super::parts::Parts;
use super::password::Password;
use super::progress::{Progress, Step};
use losos_page::html::{el, El, Html};
use losos_page::i18n::Messages;
use losos_page::icons;
use losos_page::ui::{self, Size, Variant};

/// The box cannot take a password yet.
pub(crate) struct Waiting {
    /// What it waits for, in lososd's own words.
    pub(crate) reason: Option<String>,
    pub(crate) seconds: u64,
    /// The last check got no answer at all.
    pub(crate) unreachable: bool,
}

/// What was wrong with the form that was sent.
pub(crate) enum Fault {
    Name(String),
    Password(String),
}

pub(crate) struct Choose<'a> {
    pub(crate) messages: &'a Messages,
    pub(crate) progress: &'a Progress,
    pub(crate) waiting: Option<Waiting>,
    pub(crate) fault: Option<Fault>,
    /// The name as it was typed, to not ask for it twice.
    pub(crate) name: &'a str,
    pub(crate) back: Option<Step>,
    pub(crate) forward: Step,
    /// Setting a password again takes the spare key, which this browser
    /// gives up once it is signed in as the person.
    pub(crate) keyed: bool,
}

impl Choose<'_> {
    pub(crate) fn draw(&self) -> Html {
        let messages = self.messages;
        let head = Parts::head(
            &messages.t("wizard.steps.password"),
            Some(&messages.t("wizard.signin.intro")),
        );
        if !self.asks() {
            let set = el("div").class("wizard-ask").child(self.done());
            return head.with(set.child(self.actions()));
        }
        let fault = self.fault.as_ref().map(|fault| match fault {
            Fault::Name(text) | Fault::Password(text) => ui::field_error("setup-problem", text),
        });
        let form = el("form")
            .attr("method", "post")
            .attr("action", "/basic/setup")
            .flag("novalidate", true)
            .class("wizard-ask wizard-choose")
            .child(ui::hidden("do", "password"))
            .child(self.waiting.as_ref().map(|waiting| self.panel(waiting)))
            .child(
                el("div")
                    .attr("data-slot", "field-group")
                    .class("group/field-group @container/field-group flex w-full flex-col gap-4")
                    .child(self.name())
                    .child(self.passwords())
                    .child(self.rules())
                    .child(fault),
            )
            .child(self.done())
            .child(self.actions());
        head.with(form)
    }

    /// Whether there is a password to send from here.
    fn asks(&self) -> bool {
        self.progress.account.is_none() || self.keyed
    }

    /// A field of the form: `placeholder` is a space, which is how the
    /// stylesheet knows it is empty.
    fn input(&self, id: &str, name: &str, value: &str, wrong: bool) -> El {
        ui::input(id, name, value)
            .attr("placeholder", " ")
            .flag("required", true)
            .flag("disabled", self.waiting.is_some())
            .when(wrong, |input| {
                input
                    .attr("aria-invalid", "true")
                    .attr("aria-describedby", "setup-problem")
            })
    }

    fn name(&self) -> Option<Html> {
        // Asked for once, at the claim.
        if self.progress.account.is_some() {
            return None;
        }
        let messages = self.messages;
        let wrong = matches!(self.fault, Some(Fault::Name(_)));
        let label = el("label")
            .attr("data-slot", "field-label")
            .attr("for", "setup-name")
            .class("text-sm text-ink select-none flex w-fit gap-2 leading-snug")
            .text(&messages.t("wizard.signin.name"));
        let hint = messages.t("wizard.signin.nameHint");
        let field = ui::field()
            .child(ui::hint(label, &hint, "setup-name-hint"))
            .child(
                self.input("setup-name", "username", self.name, wrong)
                    .attr("autocomplete", "username")
                    .attr("autocapitalize", "none")
                    .attr("spellcheck", "false"),
            );
        Some(field.into())
    }

    fn passwords(&self) -> El {
        let messages = self.messages;
        let wrong = matches!(self.fault, Some(Fault::Password(_)));
        let field = |id: &str, name: &str, label: &str| {
            let input = self
                .input(id, name, "", wrong)
                .attr("type", "password")
                .attr("autocomplete", "new-password")
                .when(name == "new-password", |input| {
                    input.attr("pattern", &Password::pattern())
                });
            ui::field()
                .child(ui::field_label(id, &messages.t(label)))
                .child(input)
        };
        el("div")
            .class("wizard-two")
            .child(field(
                "setup-password",
                "new-password",
                "wizard.signin.newPassword",
            ))
            .child(field(
                "setup-again",
                "confirm-password",
                "wizard.signin.again",
            ))
    }

    /// What was set, for someone who came back to this step.
    fn done(&self) -> Option<Html> {
        let account = self.progress.account.as_ref()?;
        let messages = self.messages;
        let row = |key: &str, value: &str| {
            Parts::readout(&messages.t(key), Parts::value("text-[15px]", value)).class("mt-2")
        };
        let mut rows = Html::new();
        if let Some(login) = &self.progress.login {
            rows.push(row("wizard.signin.done.login", login));
        }
        rows.push(row("wizard.signin.done.name", account));
        let title = messages.t("wizard.signin.done.title");
        Some(ui::alert("ok", Some(icons::CHECKMARK_CIRCLE_02), Some(&title), rows).into())
    }

    fn actions(&self) -> El {
        let messages = self.messages;
        let again = self.progress.account.is_some();
        let (look, words) = if again {
            (Variant::Outline, "wizard.signin.setDifferent")
        } else {
            (Variant::Primary, "wizard.signin.set")
        };
        let set = self.asks().then(|| {
            ui::button(look, Size::Lg)
                .attr("data-testid", "set-password")
                .flag("disabled", self.waiting.is_some())
                .text(&messages.t(words))
                .when(!again, |button| {
                    button.child(ui::icon(icons::ARROW_RIGHT_01, 18, ""))
                })
        });
        Parts::actions()
            .child(self.back.map(|to| Parts::back(messages, to)))
            .child(set.map(Html::from))
            .child(again.then(|| Parts::forward(messages, self.forward)))
    }
}
