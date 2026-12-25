//! What the setup's three forms do: set the password, sign in, go home
//! (screens/wizard/claim.ts, StepPassword.tsx's submit, StepDesktop.tsx).

use super::choose::{Fault, Waiting};
use super::finish::Phase;
use super::password::Password;
use super::progress::{Progress, Step};
use super::Setup;
use crate::host::{Answer, Direct, Host};
use crate::{signin, web};
use alloc::string::{String, ToString};
use alloc::{format, vec::Vec};
use losos_page::ui::Toast;
use losos_plugin::Response;
use serde_json::{json, Value};

/// How long the form waits for what it needs, inside the plugin's own
/// limit (manifest.json).
enum Patience {
    /// A claim whose answer was lost is asked for once more: lososd gives
    /// the same one again (backend/src/receipt.rs).
    LostMs = 5_000,
}

impl Setup<'_> {
    pub(super) fn take(self, host: &mut dyn Host) -> Response {
        let form = web::form(&self.req.body);
        match web::field(&form, "do") {
            Some("password") => self.set_password(host, &form),
            Some("sign-in") => self.sign_in(host, &form),
            Some("home") => web::see_other("/basic/")
                .header("set-cookie", &Progress::gone())
                .header("set-cookie", &web::flash_cookie("home")),
            _ => web::see_other("/basic/setup"),
        }
    }

    fn fault(&self, name: &str, password: &str, again: &str) -> Option<Fault> {
        if self.progress.account().is_none() && !Password::name_fits(name) {
            return Some(Fault::Name(self.messages.t("wizard.signin.badName")));
        }
        let mismatch = || {
            let differs = password != again;
            differs.then(|| self.messages.t("wizard.signin.mismatch"))
        };
        Password::new(password)
            .problem(&self.messages)
            .or_else(mismatch)
            .map(Fault::Password)
    }

    fn set_password(mut self, host: &mut dyn Host, form: &[(String, String)]) -> Response {
        let field = |name: &str| web::field(form, name).unwrap_or_default();
        let name = field("username").trim().to_lowercase();
        let password = field("new-password");
        self.progress.set_step(Step::Password);
        if let Some(fault) = self.fault(&name, password, field("confirm-password")) {
            return self.draw(host, 400, None, Some(fault), &name);
        }
        let first = self.progress.account().is_none();
        let answer = if first {
            self.claim(host, &json!({ "name": name, "password": password }))
        } else {
            let body = json!({ "password": password });
            self.ask(host, "POST", "/api/set-password", Some(&body))
        };
        self.progress.set_lost(first && Self::lost(&answer));
        if !answer.ok() {
            return self.not_set(host, &answer, &name);
        }
        let told = |key: &str| answer.json()[key].as_str().map(str::to_string);
        let known = self.progress.account_mut().take();
        self.progress.set_account(told("user").or(known));
        self.progress.set_since(None);
        let mut key = self.cookies.spare().clone();
        let mut session = Vec::new();
        if first {
            let login = told("name").unwrap_or(name);
            key = told("token");
            session = self.join(host, key.as_deref(), &login, password);
            self.progress.set_login(Some(login));
        }
        let who = self
            .progress
            .login()
            .as_ref()
            .or(self.progress.account().as_ref());
        let flash = format!("setup.{}", who.map_or("", String::as_str));
        let next = if key.is_some() {
            Step::Key
        } else {
            Step::Passkey
        };
        let mut resp = web::see_other(&next.href())
            .header("set-cookie", &self.progress.cookie())
            .header("set-cookie", &web::flash_cookie(&flash));
        if let Some(key) = key {
            resp = resp.header("set-cookie", &web::spare_cookie(&key));
        }
        for cookie in &session {
            resp = resp.header("set-cookie", cookie);
        }
        resp
    }

    /// Nobody answered: lososd may still have done what it was asked.
    fn lost(answer: &Answer) -> bool {
        matches!(answer.status(), 408 | 502 | 504)
    }

    /// Take the box, and once more when no answer came back.
    fn claim(&self, host: &mut dyn Host, body: &Value) -> Answer {
        let ask = Direct::build()
            .method("POST")
            .path("/api/setup/claim")
            .key(None)
            .from(Some(&self.from))
            .body(Some(body))
            .done();
        let answer = host.direct(&ask);
        if !Self::lost(&answer) {
            return answer;
        }
        host.pause(Patience::LostMs as u32);
        host.direct(&ask)
    }

    /// The password was not set: why, in the words of `describeSetPassword`.
    fn not_set(mut self, host: &mut dyn Host, answer: &Answer, name: &str) -> Response {
        let said = answer.json()["error"].as_str().map(str::to_string);
        let words = |key: &str| self.messages.t(key);
        if answer.status() == 503 && self.progress.account().is_none() {
            let title = words("wizard.signin.err.notReady");
            let since = *self.progress.since_mut().get_or_insert(self.now);
            self.toasts.push(
                Toast::build()
                    .tone("done")
                    .title(title)
                    .body(said.clone().unwrap_or_default())
                    .done(),
            );
            let waiting = Waiting::build()
                .reason(said)
                .seconds(self.now.saturating_sub(since))
                .unreachable(false)
                .done();
            return self.draw(host, 503, Some(waiting), None, name);
        }
        if self.progress.lost() {
            self.unanswered();
            return self.draw(host, answer.status(), None, None, name);
        }
        let body = match answer.status() {
            503 => words("wizard.signin.err.notReady"),
            401 => words("wizard.signin.err.unauthorized"),
            404 | 405 => words("wizard.signin.err.missing"),
            _ => said.unwrap_or_else(|| words("wizard.noAnswer")),
        };
        let title = words("wizard.signin.notSet");
        self.toasts
            .push(Toast::build().tone("error").title(title).body(body).done());
        let status = answer.status().max(400);
        self.draw(host, status, None, None, name)
    }

    /// The last step's own form, when it had to ask again.
    fn sign_in(mut self, host: &mut dyn Host, form: &[(String, String)]) -> Response {
        self.progress.set_step(Step::Finish);
        let from = web::forwarded(self.req);
        if self.progress.account().is_none() || self.http() {
            // LosOS Login is on https only.
            return web::see_other("/basic/setup");
        }
        match signin::Steps::password(host, &from, &self.messages, form) {
            signin::Outcome::Go(resp) => {
                let mut on = web::see_other("/basic/setup?step=finish&tried=1");
                for (name, value) in resp.headers.iter().filter(|(name, _)| name == "set-cookie") {
                    on = on.header(name, value);
                }
                on
            }
            signin::Outcome::Again(..) => {
                self.draw_finish(host, 401, Phase::Password { refused: true })
            }
            signin::Outcome::Down => self.draw_finish(host, 503, Phase::Starting),
        }
    }
}
