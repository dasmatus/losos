//! The first run without a script, at `/basic/setup`: the script page's
//! five steps (admin-ui/app/src/screens/Wizard.tsx), each its own page.
//! Two cookies hold what that page keeps in memory: how far it is
//! ([`progress`]) and the spare key. The password is in neither: it signs in
//! to LosOS Login while the form that carried it is answered.

mod cells;
mod choose;
mod draw;
mod facts;
mod finish;
mod join;
mod keep;
mod last;
mod long_date;
mod parts;
mod password;
mod progress;
mod scene;
mod send;
mod steps;
mod trust;

pub(crate) use progress::{Progress, Signed};
pub(crate) use scene::Scene;

use crate::cookies::Cookies;
use crate::host::{Direct, Forwarded, Host, Named};
use crate::{view, web};
use choose::Waiting;
use facts::Facts;
use losos_page::i18n::Messages;
use losos_page::ui::Toast;
use losos_plugin::{Request, Response};
use progress::Step;
use serde_json::Value;
use steps::Steps;

/// One request to the first run.
pub(crate) struct Setup<'r> {
    req: &'r Request,
    cookies: &'r Cookies,
    now: u64,
    from: Forwarded,
    messages: Messages,
    facts: Option<Facts>,
    progress: Progress,
    toasts: Vec<Toast>,
    /// The step is not the one this browser was on: the cells clear off it.
    moved: bool,
}

impl<'r> Setup<'r> {
    /// Whether this box still waits for its first person.
    pub(crate) fn due(host: &mut dyn Host) -> bool {
        Self::claim_state(host).is_some_and(|state| state["claimed"] == false)
    }

    fn claim_state(host: &mut dyn Host) -> Option<Value> {
        let ask = Direct {
            method: "GET",
            path: "/api/setup/claim",
            ..Direct::default()
        };
        host.direct(&ask).value()
    }

    pub(crate) fn answer(
        host: &mut dyn Host,
        req: &'r Request,
        cookies: &'r Cookies,
        now: u64,
    ) -> Response {
        let mut from = web::forwarded(req);
        // The claim is checked against the address as the browser has it.
        from.host = Named::host(req);
        let state = host.setup_state();
        let setup = Setup {
            req,
            cookies,
            now,
            from,
            messages: view::messages(host, crate::locale_of(req, &cookies.prefs)),
            facts: state.and_then(|state| Facts::of(&state)),
            progress: cookies
                .setup
                .clone()
                .unwrap_or_else(|| Progress::new(Step::Trust)),
            toasts: Vec::new(),
            moved: false,
        };
        if req.method == "POST" {
            setup.take(host)
        } else {
            setup.show(host)
        }
    }

    fn http(&self) -> bool {
        self.from.proto == "http"
    }

    fn steps(&self) -> Steps {
        let certificate = self
            .facts
            .as_ref()
            .is_some_and(|facts| facts.certificate.is_some());
        Steps {
            trust: self.http() && certificate,
            key: self.progress.account.is_none() || self.cookies.spare.is_some(),
        }
    }

    /// Setup is not this browser's to do: on to the box's pages.
    fn leave(&self) -> Response {
        let next = web::safe_back(web::query(self.req, "next").as_deref());
        let here = !self.http() || self.cookies.spare.is_some();
        let to = if here {
            next
        } else {
            format!("https://{}{next}", web::forwarded(self.req).host)
        };
        web::see_other(&to).header("set-cookie", &Progress::gone())
    }

    fn show(mut self, host: &mut dyn Host) -> Response {
        let mut waiting = None;
        if self.progress.account.is_none() {
            let state = Self::claim_state(host);
            if state.as_ref().is_none_or(|state| state["claimed"] != true) {
                waiting = self.waiting(state.as_ref());
            } else if self.progress.lost {
                self.unanswered();
                self.progress.step = Step::Password;
            } else {
                return self.leave();
            }
        } else if self.http() && self.cookies.spare.is_none() {
            // Nothing signs this page in: only https has LosOS Login.
            return self.leave();
        }
        self.told();
        let asked = web::query(self.req, "step").and_then(|code| Step::from_code(&code));
        let step = self.steps().settle(
            asked.unwrap_or(self.progress.step),
            self.progress.account.is_some(),
        );
        self.moved = self.cookies.setup.is_some() && step != self.progress.step;
        self.progress.step = step;
        if step == Step::Finish {
            return self.finish(host);
        }
        self.draw(host, 200, waiting, None, "")
    }

    /// What the box waits for before it can take a password.
    fn waiting(&mut self, state: Option<&Value>) -> Option<Waiting> {
        if state.is_some_and(|state| state["ready"] != false) {
            if self.progress.since.take().is_some() {
                self.toasts.push(Toast {
                    tone: "done",
                    title: self.messages.t("wizard.signin.readyTitle"),
                    body: self.messages.t("wizard.signin.readyBody"),
                });
            }
            return None;
        }
        let since = *self.progress.since.get_or_insert(self.now);
        Some(Waiting {
            reason: state.and_then(|state| state["waitingFor"].as_str().map(str::to_string)),
            seconds: self.now.saturating_sub(since),
            unreachable: state.is_none(),
        })
    }

    /// A claim was sent and no answer came back.
    fn unanswered(&mut self) {
        self.toasts.push(Toast {
            tone: "error",
            title: self.messages.t("wizard.noAnswer"),
            body: self.messages.t("wizard.signin.err.lost"),
        });
    }

    /// The word a set password leaves for the next step.
    fn told(&mut self) {
        let name = self.cookies.flash.as_deref();
        if let Some(name) = name.and_then(|flash| flash.strip_prefix("setup.")) {
            let vars = [("name", name.into())];
            self.toasts.push(Toast {
                tone: "success",
                title: self.messages.t("wizard.signin.done.title"),
                body: self.messages.tv("wizard.signin.done.toast", &vars),
            });
        }
    }
}

#[cfg(test)]
mod tests;
