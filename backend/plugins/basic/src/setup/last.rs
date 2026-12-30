//! The last step of a page asked for: who this browser is signed in as, or
//! how it can be (StepDesktop.tsx's effect).

use super::finish::Phase;
use super::progress::Signed;
use super::Setup;
use crate::host::{Answer, Direct, Host};
use crate::{signin, web};
use losos_plugin::Response;
use serde_json::Value;

impl Setup<'_> {
    /// The last step: who this browser is signed in as, or how to be.
    pub(super) fn finish(mut self, host: &mut dyn Host) -> Response {
        let here = |how: Signed| how != Signed::PlainHttp || self.http();
        if self.progress.signed().is_some_and(here) {
            return self.home();
        }
        // Come over from plain http to sign in, which it could not there.
        self.progress.set_signed(None);
        if self.http() {
            return self.signed(Signed::PlainHttp);
        }
        if self.no_login(host) {
            return self.signed(Signed::NoLogin);
        }
        let session = self.cookies.session().as_deref();
        let opens = session.is_some_and(|session| {
            host.login(
                "GET",
                "authz/auth-request",
                &web::forwarded(self.req),
                Some(session),
                None,
            )
            .is_some_and(|answer| answer.status() == 200)
        });
        if opens {
            return self
                .signed(Signed::Person)
                .header("set-cookie", &web::spare_gone());
        }
        if web::query(self.req, "tried").is_some() && self.cookies.spare().is_some() {
            return self.signed(Signed::Address);
        }
        let phase = if signin::login_up(host, &web::forwarded(self.req)) {
            Phase::Password { refused: false }
        } else {
            Phase::Starting
        };
        self.draw_finish(host, 200, phase)
    }

    /// Whether this box is without LosOS Login: the spare key is told.
    pub(super) fn no_login(&self, host: &mut dyn Host) -> bool {
        self.ask(host, "GET", "/api/me", None)
            .value()
            .is_some_and(|me| me["standalone"] == false)
    }

    /// One of lososd's routes with the spare key, when this browser has it.
    pub(super) fn ask(
        &self,
        host: &mut dyn Host,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> Answer {
        host.direct(
            &Direct::build()
                .method(method)
                .path(path)
                .key(self.cookies.spare().as_deref())
                .from(None)
                .body(body)
                .done(),
        )
    }

    pub(super) fn signed(&mut self, how: Signed) -> Response {
        self.progress.set_signed(Some(how));
        self.home()
    }

    /// The desktop, with the last step over it.
    pub(super) fn home(&self) -> Response {
        web::see_other("/basic/")
            .header("set-cookie", &self.progress.cookie())
            .header("set-cookie", &web::flash_cookie("arrive"))
    }
}
