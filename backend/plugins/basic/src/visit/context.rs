//! The page's context: the person, their words, the sidebar and the
//! stylesheets, read from the box in the order the page has always read
//! them.

use super::Visit;
use crate::host::Host;
use crate::view::{self, Ctx, Me};
use crate::{custom, locale_of, web, Cookies};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use losos_page::i18n::Messages;
use losos_page::pin_links::PinLinks;
use losos_page::shell::NavEntry;
use losos_plugin::Request;
use serde_json::Value;

impl Visit<'_> {
    /// The context for `me`, with the administrator's changed pages and
    /// the person's look, which the pages read again.
    pub(super) fn context(
        host: &mut dyn Host,
        req: &Request,
        cookies: &Cookies,
        me: Me,
        here: String,
        path: String,
    ) -> (Ctx, Option<Value>, Option<Value>) {
        let locale = locale_of(req, cookies.prefs());
        let m = view::messages(host, locale);
        let mut assets = view::assets(host);
        assets
            .styles_mut()
            .push(format!("/basic/counts.css?lang={}", locale.code()));
        // The pages an administrator changed, and their stylesheet, last so an
        // equal rule of theirs wins (crate::custom).
        let changed = if me.locked() {
            None
        } else {
            host.get("/api/pages")
        };
        if let Some(href) = custom::style_href(changed.as_ref()) {
            assets.styles_mut().push(href);
        }
        let office = !me.locked() && host.office_folder();
        let nav = view::nav(&me, &m, &path, office);
        let person = me.person(&m);
        let pins = if me.locked() {
            None
        } else {
            host.get("/api/pins")
                .map(|pins| Self::pins(host, req, &pins, &m))
        };
        // The person's own background, under every page as on the script page.
        let look = host.get("/api/look");
        if let Some(backdrop) = look.as_ref().and_then(view::Backdrop::of) {
            assets.styles_mut().push(backdrop.sheet());
        }
        // The box's own name at the sidebar's head, as the script page's
        // useBoxName reads it; "this box" when it has none or it is not ours.
        let box_name = if me.locked() {
            None
        } else {
            host.get("/api/settings")
                .and_then(|s| s["hostName"].as_str().map(str::to_string))
                .filter(|n| !n.is_empty())
        };
        let ctx = Ctx::build()
            .m(m)
            .box_name(box_name)
            .prefs(cookies.prefs().clone())
            .assets(assets)
            .me(me)
            .person(person)
            .nav(nav)
            .path(path)
            .here(here)
            .rail_moved(cookies.flash().as_deref() == Some("rail"))
            .refresh(None)
            .pins(pins)
            .page(None)
            .done();
        (ctx, changed, look)
    }

    /// The pins as links. What runs on the box is asked only for a pin
    /// that opens one of them.
    fn pins(
        host: &mut dyn Host,
        req: &Request,
        pins: &Value,
        messages: &Messages,
    ) -> Vec<NavEntry> {
        let running = if PinLinks::open_a_port(pins) {
            host.get("/api/services")
        } else {
            None
        };
        PinLinks::new(messages)
            .with_running(running.unwrap_or_default())
            .with_origin(web::forwarded(req).origin())
            .of(pins)
    }
}
