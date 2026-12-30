//! The end of the first run (App.tsx's `desktop-stage`): the Overview
//! drawn small and out of reach behind the setup's last card, and grown to
//! the whole window once the owner says "Let's go".

use crate::cookies::Cookies;
use crate::host::Host;
use crate::setup::{Progress, Scene, Signed};
use crate::view::Ctx;
use crate::web;
use alloc::string::String;
use losos_page::html::{El, Html};
use losos_plugin::Request;

pub(super) enum Arrival {
    /// Behind the last card.
    Preview {
        progress: Progress,
        how: Signed,
        no_tpm: bool,
        /// The box's name in the browser's address bar.
        host: String,
        /// This page follows the setup's own, and is not a reload.
        arrived: bool,
    },
    /// The page the card gave way to.
    Home,
}

impl Arrival {
    pub(super) fn of(
        host: &mut dyn Host,
        req: &Request,
        cookies: &Cookies,
        ctx: &mut Ctx,
    ) -> Option<Arrival> {
        if let Some((progress, how)) = cookies
            .setup()
            .as_ref()
            .and_then(|progress| Some((progress, progress.signed()?)))
        {
            ctx.assets_mut().styles_mut().extend(Scene::sheet(host));
            // A picture of the desktop: nothing in it asks again.
            ctx.set_refresh(None);
            return Some(Arrival::Preview {
                progress: progress.clone(),
                how,
                host: web::forwarded(req).host().clone(),
                arrived: cookies.flash().as_deref() == Some("arrive"),
                no_tpm: Scene::runs_without_tpm(host.get("/api/options").as_ref()),
            });
        }
        (cookies.flash().as_deref() == Some("home")).then_some(Arrival::Home)
    }

    pub(super) fn page(&self, ctx: &Ctx, title: &str, main: Html) -> Html {
        let frame = ctx.frame(title);
        let stage = |name: &str, shell: El| {
            shell
                .class("desktop-stage")
                .attr("data-testid", "desktop")
                .attr("data-stage", name)
        };
        let body = match self {
            Arrival::Home => stage("home", frame.shell(main)).into(),
            Arrival::Preview {
                progress,
                how,
                no_tpm,
                host,
                arrived,
            } => Html::from(
                stage("preview", frame.shell(main))
                    .class("h-dvh overflow-hidden")
                    .flag("inert", true),
            )
            .with(Scene::dock(
                ctx.m(),
                progress,
                *how,
                *no_tpm,
                host,
                *arrived,
            )),
        };
        frame.document(&body)
    }
}
