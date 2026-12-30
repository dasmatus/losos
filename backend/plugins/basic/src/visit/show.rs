//! A signed-in page drawn: the overview, a settings pane, or a page the
//! no-script pages only name.

use super::arrival::Arrival;
use super::Visit;
use crate::host::Host;
use crate::settings::Watch;
use crate::store::{Asked, Store};
use crate::tour::Tour;
use crate::{pages, problems, view, web};
use alloc::{format, string::String};
use losos_page::html::Html;
use losos_page::icons;
use losos_plugin::Response;
use serde_json::Value;

impl Visit<'_> {
    /// The page at this visit's address.
    pub(crate) fn show(&mut self, host: &mut dyn Host) -> Response {
        let path = self.ctx.path().clone();
        let ctx = &self.ctx;
        let asked = Asked::of(self.req, ctx.me().admin());
        if path == "/apps" && asked.again() && ctx.me().pane_open("apps") {
            return Store::reread(host, &asked, ctx.me().admin());
        }
        let (status, title, main) = match (path.as_str(), view::Panes::pane_at(&path)) {
            ("/", _) => self.overview(host),
            ("/search", _) => {
                let q = web::query(self.req, "q").unwrap_or_default();
                (200, ctx.m().t("palette.title"), pages::search(ctx, &q))
            }
            ("/tour", _) => (200, ctx.m().t("tour.menu.take"), Tour::page(host, ctx)),
            // Pages the no-JS frame has no form of yet.
            ("/pins", _) => {
                let title = ctx.m().t("pins.edit");
                (200, title.clone(), pages::later(ctx, &title, icons::PIN))
            }
            (_, Some(p)) if !ctx.me().pane_open(p) => (
                404,
                ctx.m().t("basic.notFound.title"),
                pages::not_found(ctx),
            ),
            ("/apps", _) => self.store(host, &asked),
            (_, Some(p)) => self.pane(host, p),
            _ => match pages::label_of(ctx, &path) {
                Some((label, glyph)) => (200, label.clone(), pages::later(ctx, &label, glyph)),
                None => (
                    404,
                    ctx.m().t("basic.notFound.title"),
                    pages::not_found(ctx),
                ),
            },
        };
        self.finish(status, &title, main)
    }

    /// The Overview, or the administrator's page in its place.
    fn overview(&mut self, host: &mut dyn Host) -> (u16, String, Html) {
        let o = pages::Overview::read(host, web::forwarded(self.req).host(), self.ctx.m());
        if o.status().building() {
            self.ctx.set_refresh(Some(5));
        }
        self.ctx.set_page(Some("overview"));
        self.arrival = Arrival::of(host, self.req, self.cookies, &mut self.ctx);
        let custom = self.custom("overview");
        (
            200,
            self.ctx.m().t("shell.nav.overview"),
            pages::overview(host, &self.ctx, &o, custom.as_deref()),
        )
    }

    /// The Store's page `?view=` names.
    fn store(&mut self, host: &mut dyn Host, asked: &Asked) -> (u16, String, Html) {
        asked.view().mark(self.ctx.nav_mut());
        self.ctx.set_here(asked.view().href());
        let page = Store::read(host, &self.ctx, asked);
        let (again, title, main) = (page.again(), page.title(), page.main());
        if again {
            self.ctx.set_refresh(Some(3));
        }
        (200, title, main)
    }

    /// The settings pane `pane`, which this person may open.
    fn pane(&mut self, host: &mut dyn Host, pane: &str) -> (u16, String, Html) {
        let idle = pages::Rebuild::new(Watch::Idle);
        let empty = Value::Null;
        let label = |ctx: &crate::view::Ctx| ctx.m().t(&format!("settings.panes.{pane}.label"));
        match pane {
            "storage" => {
                let st = host.get("/api/storage");
                self.ctx.set_page(Some("settings.storage"));
                let custom = self.custom("settings.storage");
                let rebuild = self.rebuild.as_ref().unwrap_or(&idle);
                let main = pages::storage(&self.ctx, st.as_ref(), rebuild, custom.as_deref());
                (200, label(&self.ctx), main)
            }
            "network" => {
                let answer = host.get("/api/domains");
                if pages::domains_waiting(answer.as_ref()) && self.ctx.refresh().is_none() {
                    self.ctx.set_refresh(Some(30));
                }
                let ctx = &self.ctx;
                let domains = pages::domains(ctx, answer.as_ref(), false);
                let settings = self.settings.as_ref().unwrap_or(&empty);
                let rebuild = self.rebuild.as_ref().unwrap_or(&idle);
                let main = pages::network(ctx, settings, rebuild, None, domains);
                (200, label(ctx), main)
            }
            "problems" => self.problems(host),
            _ => {
                let ctx = &self.ctx;
                let settings = self.settings.as_ref().unwrap_or(&empty);
                let rebuild = self.rebuild.as_ref().unwrap_or(&idle);
                let main = match pane {
                    "look" => pages::look(ctx, self.look.as_ref()),
                    "hardware" => pages::hardware(ctx, settings, rebuild),
                    "security" => {
                        let options = host.get("/api/options");
                        pages::security(ctx, settings, options.as_ref(), rebuild)
                    }
                    _ => pages::later(ctx, &label(ctx), view::pane_glyph(pane)),
                };
                (200, label(ctx), main)
            }
        }
    }

    /// The problems pane, and the report it is reading.
    fn problems(&mut self, host: &mut dyn Host) -> (u16, String, Html) {
        let list = host.get("/api/problems");
        let reading = web::query(self.req, "read")
            .filter(|id| problems::id_ok(id))
            .map(|id| problems::Reading::read(host, &id));
        if reading.as_ref().is_some_and(problems::Reading::waiting) {
            self.ctx.set_refresh(Some(3));
        }
        (
            200,
            self.ctx.m().t("settings.panes.problems.label"),
            problems::pane(&self.ctx, list.as_ref(), reading.as_ref()),
        )
    }
}
