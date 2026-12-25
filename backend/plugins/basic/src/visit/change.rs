//! A form sent to a signed-in page: the change it asks for, then back to
//! the page with a word for it.

use super::Visit;
use crate::host::Host;
use crate::store::{Asked, Change};
use crate::view;
use crate::{pages, problems, web};
use alloc::string::{String, ToString};
use losos_plugin::Response;
use serde_json::json;

impl Visit<'_> {
    /// The change a form asks for, then back to the page.
    pub(crate) fn change(&self, host: &mut dyn Host) -> Response {
        let here = self.ctx.here();
        let form = web::form(&self.req.body);
        let pane = view::Panes::pane_at(self.ctx.path());
        let busy = self.rebuild.as_ref().is_some_and(pages::Rebuild::busy);
        let me = self.ctx.me();
        match (self.ctx.path().as_str(), pane) {
            ("/apps", _) if me.pane_open("apps") => Change::build()
                .form(&form)
                .asked(&Asked::of(self.req, me.admin()))
                .now(self.now)
                .done()
                .make(host),
            ("/storage", _)
                if me.pane_open("storage") && web::field(&form, "grow") == Some("1") && !busy =>
            {
                let answer = host.call("POST", "/api/grow", None, &[]);
                web::see_other(here)
                    .header("set-cookie", &web::flash_cookie(&pages::grow_word(&answer)))
            }
            (_, Some("network"))
                if me.pane_open("network")
                    && (web::field(&form, "domain-add").is_some()
                        || web::field(&form, "domain-remove").is_some()) =>
            {
                self.change_domain(host, &form)
            }
            (_, Some("look")) if me.pane_open("look") => self.change_look(host, &form),
            (_, Some("problems")) if me.pane_open("problems") => {
                web::see_other(&problems::post(host, self.req, here))
            }
            (_, Some(p @ ("network" | "hardware" | "security"))) if me.pane_open(p) && !busy => {
                self.change_settings(host, &form, p)
            }
            _ => web::see_other(here),
        }
    }

    /// A domain added or removed on the network pane.
    fn change_domain(&self, host: &mut dyn Host, form: &[(String, String)]) -> Response {
        let here = self.ctx.here();
        let removed = web::field(form, "domain-remove");
        let domain = removed
            .or_else(|| web::field(form, "domain-add"))
            .unwrap_or_default()
            .trim()
            .trim_end_matches('.')
            .to_lowercase();
        if domain.is_empty() {
            return web::see_other(here);
        }
        let route = if removed.is_some() {
            "/api/domains/remove"
        } else {
            "/api/domains"
        };
        let body = json!({ "domain": domain }).to_string();
        let answer = host.call("POST", route, Some("application/json"), body.as_bytes());
        let word = pages::domain_word(&answer, removed.map(|_| domain.as_str()));
        web::see_other(here).header("set-cookie", &web::flash_cookie(&word))
    }

    /// A background or a veil picked on the look pane.
    fn change_look(&self, host: &mut dyn Host, form: &[(String, String)]) -> Response {
        let here = self.ctx.here();
        let (body, veil) = if let Some(name) = web::field(form, "background") {
            let choice = if name == "none" {
                json!({ "kind": "none" })
            } else {
                json!({ "kind": "shipped", "name": name })
            };
            (json!({ "background": choice }), false)
        } else if let Some(veil) = web::field(form, "veil").and_then(|v| v.parse::<u8>().ok()) {
            (json!({ "veil": veil }), true)
        } else {
            return web::see_other(here);
        };
        let answer = host.call(
            "POST",
            "/api/look",
            Some("application/json"),
            body.to_string().as_bytes(),
        );
        web::see_other(here).header(
            "set-cookie",
            &web::flash_cookie(&pages::look_word(&answer, veil)),
        )
    }
}
