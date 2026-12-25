//! The spare-key form, for when the journal is all that answers.

use super::encode;
use crate::html::{el, Html};
use crate::i18n::Messages;
use crate::logs::PATH;
use crate::ui::{Size, Variant};
use crate::{icons, ui};
use alloc::format;

/// The spare-key form, for when the journal is all that answers.
pub struct SignIn;

impl SignIn {
    /// The page a visitor who is not an administrator gets: sign in with
    /// LosOS Login (lososd's page, when it answers) or the spare key, which
    /// this page checks itself, so it works while lososd is down.
    #[must_use]
    pub fn sign_in(words: &Messages, next: &str, wrong: bool, login: bool) -> Html {
        let card = ui::card().class("mx-auto mt-6 w-full max-w-md").child(
            el("div")
                .class("flex flex-col gap-1.5 px-5 pt-5 pb-3")
                .child(
                    el("h1")
                        .class("text-[17px] leading-tight font-semibold tracking-tight")
                        .text(&words.t("logs.signIn.title")),
                )
                .child(
                    el("p")
                        .class("text-[13px] leading-snug text-ink")
                        .text(&words.t("logs.signIn.body")),
                ),
        );
        let login_link = login.then(|| {
            Html::from(
                el("div").class("px-5 pb-3").child(
                    ui::link_button(
                        &format!("/basic/sign-in?next={}", encode(next)),
                        Variant::Primary,
                        Size::Md,
                    )
                    .class("w-full")
                    .text(&words.t("logs.signIn.login")),
                ),
            )
        });
        let key =
            el("form")
                .attr("method", "post")
                .attr("action", &format!("{PATH}/key"))
                .class("flex flex-col gap-3 border-t border-hair px-5 py-4")
                .child(ui::hidden("next", next))
                .child(
                    ui::field()
                        .child(ui::field_label("logs-key", &words.t("logs.signIn.key")))
                        .child(
                            ui::input("logs-key", "key", "")
                                .attr("type", "password")
                                .attr("autocomplete", "off")
                                .attr("spellcheck", "false")
                                .flag("required", true)
                                .attr("aria-invalid", if wrong { "true" } else { "false" })
                                .class("w-full font-mono"),
                        )
                        .child(wrong.then(|| {
                            ui::field_error("logs-key-error", &words.t("logs.signIn.wrong"))
                        })),
                )
                .child(
                    ui::button(
                        if login {
                            Variant::Secondary
                        } else {
                            Variant::Primary
                        },
                        Size::Md,
                    )
                    .text(&words.t("logs.signIn.keySubmit")),
                );
        card.child(login_link).child(key).into()
    }

    /// The page a signed-in person who is not an administrator gets.
    #[must_use]
    pub fn denied(words: &Messages) -> Html {
        ui::empty(
            icons::SQUARE_LOCK_01,
            &words.t("logs.denied.title"),
            &words.t("logs.denied.body"),
        )
        .into()
    }
}
