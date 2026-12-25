//! The sign-in pages.

use super::{cookies, host, locale_of, setup, signin, view, web};
use alloc::format;
use cookies::Cookies;
use host::Host;
use losos_page::i18n::Messages;
use losos_page::shell;
use losos_plugin::{Request, Response};

/// The sign-in pages.
pub(super) struct SignIn;

impl SignIn {
    pub(super) fn sign_in_parts(
        host: &mut dyn Host,
        req: &Request,
        cookies: &Cookies,
    ) -> (Messages, shell::Assets) {
        let locale = locale_of(req, cookies.prefs());
        let m = view::messages(host, locale);
        let mut assets = view::assets(host);
        assets
            .styles_mut()
            .push(format!("/basic/counts.css?lang={}", locale.code()));
        (m, assets)
    }

    pub(super) fn sign_in_page(host: &mut dyn Host, req: &Request, cookies: &Cookies) -> Response {
        let next = web::safe_back(web::query(req, "next").as_deref());
        let mode = signin::mode_of(req);
        let fwd = web::forwarded(req);
        // Already in: straight on.
        if mode == signin::Mode::Password {
            if let Some(session) = cookies.session().as_deref() {
                if let Some(a) = host.login("GET", "authz/auth-request", &fwd, Some(session), None)
                {
                    if a.status() == 200 {
                        return web::see_other(&next);
                    }
                }
            }
        }
        let starting = mode == signin::Mode::Password && !signin::login_up(host, &fwd);
        // LosOS Login starts with the box's first person: until then, setup.
        if starting && setup::Setup::due(host) {
            return web::see_other("/basic/setup");
        }
        let (m, assets) = Self::sign_in_parts(host, req, cookies);
        let html = signin::render(
            &signin::SignInPage::build()
                .m(&m)
                .prefs(cookies.prefs())
                .assets(&assets)
                .mode(mode)
                .next(&next)
                .starting(starting)
                .problem(None)
                .name("")
                .done(),
        );
        web::page(if starting { 503 } else { 200 }, html)
    }
}
