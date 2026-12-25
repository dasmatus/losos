//! One signed-in page: who is asking, what the browser carries and what
//! the box says, read once for the change ([`Visit::change`]) or the page
//! drawn ([`Visit::show`]).

use alloc::{format, string::String, vec::Vec};

mod arrival;
mod change;
mod context;
mod settings_change;
mod show;

use crate::host::Host;
use crate::settings::{Mine, Watch};
use crate::view::{self, Ctx, Me};
use crate::{custom, pages, store, web, Cookies};
use losos_page::html::Html;
use losos_page::ui::Toast;
use losos_plugin::{Request, Response};
use serde_json::Value;

/// What a signed-in page reads before it changes or draws anything.
pub(crate) struct Visit<'r> {
    req: &'r Request,
    cookies: &'r Cookies,
    now: u64,
    ctx: Ctx,
    /// The pages an administrator changed and their stylesheet.
    changed: Option<Value>,
    look: Option<Value>,
    /// For the mesh notice and every settings pane.
    settings: Option<Value>,
    toasts: Vec<Toast>,
    extra_cookies: Vec<String>,
    /// The first run ends on this page.
    arrival: Option<arrival::Arrival>,
    /// This browser's rebuild, on the pages that watch it.
    rebuild: Option<pages::Rebuild>,
}

impl<'r> Visit<'r> {
    /// Everything the page reads, or the way to the sign-in page.
    pub(crate) fn open(
        host: &mut dyn Host,
        req: &'r Request,
        cookies: &'r Cookies,
        now: u64,
    ) -> Result<Self, Response> {
        let (here, path) = crate::addresses(req);
        let me = host
            .get("/api/me")
            .map(|me_json| Me::from_json(&me_json))
            .filter(|me| me.name().is_some() || me.spare_key())
            .ok_or_else(|| web::see_other(&format!("/basic/sign-in?next={here}")))?;
        let (ctx, changed, look) = Self::context(host, req, cookies, me, here, path);
        let mut visit = Visit {
            req,
            cookies,
            now,
            ctx,
            changed,
            look,
            settings: None,
            toasts: Vec::new(),
            extra_cookies: Vec::new(),
            arrival: None,
            rebuild: None,
        };
        visit.flash_toasts();
        visit.settings = if visit.ctx.me().pane_open("network") || visit.ctx.me().admin() {
            host.get("/api/settings")
        } else {
            None
        };
        visit.mesh_again();
        visit.watch_rebuild(host);
        Ok(visit)
    }

    /// The words a change left for this page, as toasts.
    fn flash_toasts(&mut self) {
        let Some(flash) = self.cookies.flash().as_deref() else {
            return;
        };
        let m = self.ctx.m();
        let words = [
            pages::grow_toast(m, flash),
            pages::domain_toast(m, flash),
            pages::look_toast(m, flash),
            store::Flash::toast(m, flash),
        ];
        self.toasts.extend(words.into_iter().flatten());
        if let Some(why) = flash.strip_prefix("nostart") {
            let why = why
                .strip_prefix('.')
                .map(web::decode)
                .filter(|w| !w.is_empty());
            self.toasts.push(pages::not_started(m, why.as_deref()));
        }
    }

    /// On a mesh again: the mesh notice may come back the next time.
    fn mesh_again(&mut self) {
        if self.ctx.prefs().is_off("mesh")
            && self
                .settings
                .as_ref()
                .is_some_and(|s| s["clusterEnable"] == true && s["sharingMyStorage"] == true)
        {
            self.ctx.prefs_mut().off_mut().retain(|o| o != "mesh");
            self.extra_cookies
                .push(web::prefs_cookie(&self.ctx.prefs().encode()));
        }
    }

    /// Settings panes and the overview watch this browser's rebuild.
    fn watch_rebuild(&mut self, host: &mut dyn Host) {
        let pane = view::Panes::pane_at(self.ctx.path());
        let watches = *self.ctx.path() == "/"
            || matches!(pane, Some("network" | "hardware" | "security" | "storage"));
        if !watches {
            return;
        }
        let rebuild = pages::rebuild(host, self.cookies.job().as_ref(), self.now);
        if let Some(t) = rebuild.toast(self.ctx.m()) {
            self.toasts.push(t);
        }
        if matches!(*rebuild.watch(), Watch::Ended { .. })
            || (self.cookies.job().is_some() && *rebuild.watch() == Watch::Idle)
        {
            self.extra_cookies.push(Mine::gone());
        }
        if rebuild.busy() {
            self.ctx.set_refresh(Some(4));
        }
        self.rebuild = Some(rebuild);
    }

    /// `main` in the page's frame, with the cookies this visit sets.
    fn finish(&self, status: u16, title: &str, main: Html) -> Response {
        let notice = pages::mesh_notice(&self.ctx, self.settings.as_ref());
        let html = match &self.arrival {
            Some(arrival) => arrival.page(&self.ctx, title, notice.with(main)),
            None => pages::frame(&self.ctx, title, notice, &self.toasts, main),
        };
        let mut resp = web::page(status, html);
        for c in &self.extra_cookies {
            resp = resp.header("set-cookie", c);
        }
        resp
    }

    /// An administrator's changed page `id`, when there is one.
    fn custom(&self, id: &str) -> Option<String> {
        custom::changed(self.changed.as_ref(), id)
    }
}
