//! The sign-in dialog's fields for each way in, and its link to the other
//! way.

use super::{starting_box, Mode, SignInPage};
use alloc::{format, string::String};
use losos_page::html::{el, Html};
use losos_page::ui;

impl SignInPage<'_> {
    /// The id of the line that says what is wrong, for `aria-describedby`.
    pub(super) fn error_id() -> &'static str {
        "sign-in-problem"
    }

    /// Where the form posts, its button, and its fields with `problem`.
    pub(super) fn fields(
        &self,
        problem: Option<Html>,
    ) -> (&'static str, Option<String>, Option<Html>) {
        let m = self.m;
        let invalid = self.problem.is_some();
        let described = invalid.then_some(Self::error_id());
        match self.mode {
            Mode::Password if self.starting => ("/basic/sign-in", None, Some(starting_box(m))),
            Mode::Password => {
                let name = ui::field()
                    .attr_opt("data-invalid", invalid.then_some("true"))
                    .child(ui::field_label("username", &m.t("shell.signIn.nameLabel")))
                    .child(
                        ui::input("username", "username", self.name)
                            .class("w-full")
                            .attr("autocomplete", "username")
                            .attr("autocapitalize", "none")
                            .attr("spellcheck", "false")
                            .flag("required", true)
                            .flag("autofocus", self.name.is_empty()),
                    );
                let password = ui::field()
                    .attr_opt("data-invalid", invalid.then_some("true"))
                    .child(ui::field_label(
                        "password",
                        &m.t("shell.signIn.newPassword"),
                    ))
                    .child(
                        ui::input("password", "password", "")
                            .class("w-full")
                            .attr("type", "password")
                            .attr("autocomplete", "current-password")
                            .attr_opt("aria-invalid", invalid.then_some("true"))
                            .attr_opt("aria-describedby", described)
                            .flag("required", true)
                            .flag("autofocus", !self.name.is_empty()),
                    )
                    .child(problem);
                let fields = Html::from(name).with(password);
                ("/basic/sign-in", Some(m.t("shell.signIn.go")), Some(fields))
            }
            Mode::Code => {
                let field = ui::field()
                    .attr_opt("data-invalid", invalid.then_some("true"))
                    .child(ui::field_label("code", &m.t("basic.code.label")))
                    .child(
                        ui::input("code", "code", "")
                            .class("w-full")
                            .class("numeric tracking-[0.2em]")
                            .attr("inputmode", "numeric")
                            .attr("autocomplete", "one-time-code")
                            .attr("pattern", "[0-9]{6}")
                            .attr("maxlength", "6")
                            .attr_opt("aria-invalid", invalid.then_some("true"))
                            .attr_opt("aria-describedby", described)
                            .flag("required", true)
                            .flag("autofocus", true),
                    )
                    .child(problem);
                (
                    "/basic/sign-in/code",
                    Some(m.t("basic.code.go")),
                    Some(field.into()),
                )
            }
            Mode::Key => (
                "/basic/sign-in/key",
                Some(m.t("shell.signIn.unlock")),
                Some(self.key_field(problem, invalid, described)),
            ),
            Mode::Passkey => ("/basic/sign-out", Some(m.t("basic.passkey.back")), None),
        }
    }

    /// The spare admin key's field.
    fn key_field(&self, problem: Option<Html>, invalid: bool, described: Option<&str>) -> Html {
        let m = self.m;
        ui::field()
            .attr_opt("data-invalid", invalid.then_some("true"))
            .child(ui::field_label("admin-key", &m.t("shell.signIn.label")))
            .child(
                ui::input("admin-key", "key", "")
                    .class("w-full")
                    .class("numeric tracking-[0.01em]")
                    .attr("autocomplete", "off")
                    .attr("spellcheck", "false")
                    .attr("autocapitalize", "off")
                    .attr("pattern", "[0-9a-fA-F]{64}")
                    .attr_opt("aria-invalid", invalid.then_some("true"))
                    .attr_opt("aria-describedby", described)
                    .flag("required", true)
                    .flag("autofocus", true),
            )
            .child(problem)
            .child(ui::field_description(&m.t("basic.key.remembered")))
            .into()
    }

    /// The link to the other way in: the spare key, or signing in.
    pub(super) fn other_way(&self) -> Option<Html> {
        let other = match self.mode {
            Mode::Key => Some((
                format!("/basic/sign-in?next={}", self.next),
                self.m.t("shell.signIn.useSignIn"),
            )),
            Mode::Password | Mode::Passkey => Some((
                format!("/basic/sign-in?with=key&next={}", self.next),
                self.m.t("shell.signIn.useKey"),
            )),
            Mode::Code => None,
        };
        other.map(|(to, text)| {
            el("a")
                .attr("href", &to)
                .class("mt-1 self-start text-[13px] text-accent underline-offset-2 hover:underline")
                .text(&text)
                .into()
        })
    }
}
