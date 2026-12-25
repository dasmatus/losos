//! A settings pane's form: its switches and texts, checked, then applied
//! as one rebuild this browser watches.

use super::Visit;
use crate::host::Host;
use crate::settings::{self, Mine, Watch};
use crate::{encode, pages, web};
use alloc::format;
use alloc::string::{String, ToString};
use losos_plugin::Response;

impl Visit<'_> {
    /// The network, hardware or security pane's form.
    pub(super) fn change_settings(
        &self,
        host: &mut dyn Host,
        form: &[(String, String)],
        pane: &str,
    ) -> Response {
        let here = self.ctx.here();
        let (switches, texts): (&[&'static str], &[&'static str]) = match pane {
            "network" => (pages::NETWORK_SWITCHES, pages::NETWORK_TEXTS),
            "hardware" => (pages::HARDWARE, &[]),
            _ => (pages::SECURITY, &[]),
        };
        let changes = settings::changes(form, switches, texts);
        if let Some(c) = changes.iter().find(|c| c.key() == "hostName") {
            let name = c.value().as_str().unwrap_or_default();
            if !settings::host_name_ok(name) {
                return self.host_name_refused(host, name, c.value());
            }
        }
        if changes.is_empty() {
            return web::see_other(here);
        }
        match settings::apply(host, &changes) {
            Ok(job) => {
                let mine = Mine::new(
                    if job.is_empty() {
                        "started".to_string()
                    } else {
                        job
                    },
                    self.now,
                );
                web::see_other(here).header("set-cookie", &mine.cookie())
            }
            Err(refused) => {
                let why = refused.into_reason().unwrap_or_default();
                let word = format!("nostart.{}", encode(&why));
                web::see_other(here).header("set-cookie", &web::flash_cookie(&word))
            }
        }
    }

    /// The network pane again, with what was typed and why the box's name
    /// cannot be it.
    fn host_name_refused(
        &self,
        host: &mut dyn Host,
        name: &str,
        typed: &serde_json::Value,
    ) -> Response {
        let ctx = &self.ctx;
        let key = if name.is_empty() {
            "settings.form.hostEmpty"
        } else if name.len() > 63 {
            "settings.form.hostTooLong"
        } else {
            "settings.form.hostChars"
        };
        let mut shown = self.settings.clone().unwrap_or_default();
        shown["hostName"] = typed.clone();
        let problem = ctx.m().t(key);
        let idle = pages::Rebuild::new(Watch::Idle);
        let rebuild = self.rebuild.as_ref().unwrap_or(&idle);
        let title = ctx.m().t("settings.panes.network.label");
        let domains = pages::domains(ctx, host.get("/api/domains").as_ref(), true);
        let main = pages::network(ctx, &shown, rebuild, Some(&problem), domains);
        self.finish(400, &title, main)
    }
}
