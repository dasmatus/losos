//! Step 5, nearly home (screens/wizard/StepDesktop.tsx and
//! PasswordAgain.tsx): waiting for LosOS Login, asking for the password
//! once more, and who the browser is signed in as in the end.

use super::parts::Parts;
use super::progress::{Progress, Signed, Step};
use alloc::format;
use losos_page::html::{el, Html};
use losos_page::i18n::Messages;
use losos_page::icons;
use losos_page::setup_icons::SetupIcon;
use losos_page::ui::{self, Size, Variant};

/// What the step shows before anyone is signed in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Phase {
    /// LosOS Login is not answering yet; the page asks again by itself.
    Starting,
    Password {
        refused: bool,
    },
}

#[derive(losos_fields::Fields)]
#[fields(new)]
pub(crate) struct Finish<'a> {
    messages: &'a Messages,
    progress: &'a Progress,
}

impl Finish<'_> {
    pub(crate) fn draw(&self, phase: Phase, back: Option<Step>) -> Html {
        let messages = self.messages;
        let body = match phase {
            Phase::Starting => self.starting(),
            Phase::Password { refused } => self.password(refused),
        };
        // The script page has the way on here too, asleep until then.
        let go = ui::button(Variant::Primary, Size::Lg)
            .flag("disabled", true)
            .text(&messages.t("wizard.nav.letsGo"))
            .child(ui::icon(icons::ARROW_RIGHT_01, 18, ""));
        Parts::head(
            &messages.t("wizard.steps.finish"),
            Some(&messages.t("wizard.desktop.starting.body")),
        )
        .with(
            el("div").class("wizard-ask").child(body).child(
                Parts::actions()
                    .child(back.map(|to| Parts::back(messages, to)))
                    .child(go),
            ),
        )
    }

    fn starting(&self) -> Html {
        let messages = self.messages;
        let who = self.progress.login().as_ref().map_or_else(
            || messages.t("wizard.desktop.signingIn"),
            |login| {
                let vars = [("name", login.as_str().into())];
                messages.tv("wizard.desktop.signingInNamed", &vars)
            },
        );
        el("div")
            .attr("role", "status")
            .attr("data-testid", "setup-starting")
            .class("flex flex-col gap-3 text-[17px] font-medium text-ink")
            .child(el("p").text(&who))
            .child(el("p").text(&messages.t("wizard.desktop.starting.title")))
            .child(
                el("span")
                    .attr("aria-hidden", "true")
                    .class("wizard-wait")
                    .children((0..7).map(|_| el("i"))),
            )
            .into()
    }

    fn password(&self, refused: bool) -> Html {
        let messages = self.messages;
        let words = |part: &str| messages.t(&format!("wizard.desktop.password.{part}"));
        let who = match self.progress.login() {
            Some(login) => ui::hidden("username", login),
            None => ui::field()
                .child(ui::field_label("setup-login", &words("name")))
                .child(
                    ui::input("setup-login", "username", "")
                        .attr("placeholder", " ")
                        .attr("autocomplete", "username"),
                )
                .into(),
        };
        let secret = ui::input("setup-current", "password", "")
            .attr("type", "password")
            .attr("placeholder", " ")
            .attr("autocomplete", "current-password")
            .flag("autofocus", true)
            .when(refused, |input| {
                input
                    .attr("aria-invalid", "true")
                    .attr("aria-describedby", "setup-problem")
            });
        let field = ui::field()
            .child(ui::field_label("setup-current", &words("label")))
            .child(secret)
            .child(refused.then(|| ui::field_error("setup-problem", &words("wrong"))));
        el("form")
            .attr("method", "post")
            .attr("action", "/basic/setup")
            .class("wizard-choose flex max-w-md flex-col gap-4")
            .child(ui::hidden("do", "sign-in"))
            .child(Parts::text(Html::text(&words(if refused {
                "refused"
            } else {
                "again"
            }))))
            .child(
                el("div")
                    .class("flex w-full flex-col gap-4")
                    .child(who)
                    .child(field),
            )
            .child(
                el("div").child(
                    ui::button(Variant::Primary, Size::Lg)
                        .child(ui::icon(SetupIcon::LogIn.drawing(), 16, ""))
                        .text(&words("submit")),
                ),
            )
            .into()
    }

    /// The card over the desktop, once someone is signed in. On plain http
    /// it has the way to `host`'s encrypted page, to sign in there.
    pub(crate) fn home(&self, signed: Signed, back: Step, host: &str) -> Html {
        let messages = self.messages;
        let body: Html = if signed == Signed::Person {
            let words = match self.progress.login() {
                None => Html::text(&messages.t("wizard.desktop.ready")),
                Some(login) => {
                    // The sentence with a mark where the name goes.
                    let vars = [("name", "\u{1}".into())];
                    let sentence = messages.tv("wizard.desktop.readyNamed", &vars);
                    let (before, after) = sentence.split_once('\u{1}').unwrap_or((&sentence, ""));
                    Html::text(before)
                        .with(el("strong").text(login))
                        .with(Html::text(after))
                }
            };
            Parts::text(words)
                .attr("data-testid", "desktop-ready")
                .into()
        } else {
            let why = messages.t(&format!("wizard.desktop.spare.{}", signed.code()));
            ui::alert(
                "default",
                Some(icons::INFORMATION_CIRCLE),
                Some(&messages.t("wizard.desktop.spare.title")),
                el("p").text(&why),
            )
            .attr("data-testid", "desktop-spare-key")
            .into()
        };
        let plain = signed == Signed::PlainHttp;
        let encrypted = plain.then(|| {
            let page = format!("https://{host}{}", Step::Finish.href());
            let link = ui::link_button(&page, Variant::Primary, Size::Lg)
                .child(ui::icon(SetupIcon::LogIn.drawing(), 18, ""))
                .text(&messages.t("wizard.desktop.password.submit"));
            Html::from(link)
        });
        let on = [Variant::Primary, Variant::Outline][usize::from(plain)];
        let go = el("form")
            .attr("method", "post")
            .attr("action", "/basic/setup")
            .class("flex")
            .child(ui::hidden("do", "home"))
            .child(
                ui::button(on, Size::Lg)
                    .class("w-full")
                    .text(&messages.t("wizard.nav.letsGo"))
                    .child(ui::icon(icons::ARROW_RIGHT_01, 18, "")),
            );
        Parts::head(&messages.t("wizard.desktop.home"), None).with(
            el("div").class("wizard-ask").child(body).child(
                Parts::actions()
                    .child(Parts::back(messages, back))
                    .child(go)
                    .child(encrypted),
            ),
        )
    }
}
