//! The password and the code, sent on to LosOS Login.

use super::{next_of, relay, session_of, session_opens, Mode, Outcome, Problem};
use crate::host::{Forwarded, Host};
use crate::web;
use alloc::format;
use alloc::string::String;
use losos_page::i18n::Messages;
use serde_json::json;

/// The password and the code, sent on to LosOS Login.
pub struct Steps;

impl Steps {
    /// `POST /basic/sign-in`: name and password.
    pub fn password(
        host: &mut dyn Host,
        fwd: &Forwarded,
        words: &Messages,
        form: &[(String, String)],
    ) -> Outcome {
        let next = next_of(form);
        let name = web::field(form, "username")
            .unwrap_or_default()
            .trim()
            .to_lowercase();
        let password = web::field(form, "password").unwrap_or_default();
        if name.is_empty() || password.is_empty() {
            return Outcome::Again(Mode::Password, Problem(words.t("basic.signIn.wrong")), 400);
        }
        let body = json!({
            "username": name,
            "password": password,
            "keepMeLoggedIn": false,
            "targetURL": format!("{}{next}", fwd.origin()),
            "requestMethod": "GET",
        });
        let Some(answer) = host.login("POST", "firstfactor", fwd, None, Some(&body)) else {
            return Outcome::Down;
        };
        if answer.status() != 200 {
            return Outcome::Again(Mode::Password, Problem(words.t("basic.signIn.wrong")), 401);
        }
        let Some(session) = session_of(answer.cookies()) else {
            return Outcome::Again(
                Mode::Password,
                Problem(words.t("shell.signIn.noAnswer")),
                502,
            );
        };
        match session_opens(host, fwd, &session) {
            Some(true) => Outcome::Go(relay(web::see_other(&next), &answer)),
            Some(false) => {
                // A second step: a code this form can take, or a passkey it cannot.
                let info = host.login("GET", "user/info", fwd, Some(&session), None);
                let Some(info) = info.filter(|i| i.status() == 200) else {
                    return Outcome::Down;
                };
                let totp = info.json()["data"]["has_totp"] == json!(true);
                let step = if totp { "code" } else { "passkey" };
                let to = format!("/basic/sign-in?step={step}&next={next}");
                Outcome::Go(relay(web::see_other(&to), &answer))
            }
            None => Outcome::Down,
        }
    }

    /// `POST /basic/sign-in/code`: the six digits of the second step.
    pub fn code(
        host: &mut dyn Host,
        fwd: &Forwarded,
        words: &Messages,
        session: Option<&str>,
        form: &[(String, String)],
    ) -> Outcome {
        let next = next_of(form);
        let Some(session) = session else {
            return Outcome::Go(web::see_other(&format!("/basic/sign-in?next={next}")));
        };
        let token: String = web::field(form, "code")
            .unwrap_or_default()
            .chars()
            .filter(char::is_ascii_digit)
            .collect();
        if token.len() != 6 {
            return Outcome::Again(Mode::Code, Problem(words.t("basic.code.wrong")), 400);
        }
        let body = json!({ "token": token, "targetURL": format!("{}{next}", fwd.origin()) });
        match host.login("POST", "secondfactor/totp", fwd, Some(session), Some(&body)) {
            None => Outcome::Down,
            Some(a) if a.status() == 200 => Outcome::Go(relay(web::see_other(&next), &a)),
            Some(_) => Outcome::Again(Mode::Code, Problem(words.t("basic.code.wrong")), 401),
        }
    }
}
