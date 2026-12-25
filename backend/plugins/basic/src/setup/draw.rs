//! A step drawn, in the page around it.

use super::choose::{Choose, Fault, Waiting};
use super::finish::{Finish, Phase};
use super::keep::Keep;
use super::progress::Step;
use super::scene::Scene;
use super::trust::Trust;
use super::Setup;
use crate::host::Host;
use crate::web;
use alloc::string::String;
use losos_page::html::Html;
use losos_plugin::Response;

impl Setup<'_> {
    pub(super) fn draw_finish(self, host: &mut dyn Host, status: u16, phase: Phase) -> Response {
        let back = self.steps().before(Step::Finish);
        let finish = Finish::new(&self.messages, &self.progress);
        let body = finish.draw(phase, back);
        let refresh = (phase == Phase::Starting).then_some(3);
        self.respond(host, status, refresh, body)
    }

    /// Any step but the last.
    pub(super) fn draw(
        self,
        host: &mut dyn Host,
        status: u16,
        waiting: Option<Waiting>,
        fault: Option<Fault>,
        name: &str,
    ) -> Response {
        let step = self.progress.step();
        let steps = self.steps();
        let refresh = (waiting.is_some() && step == Step::Password).then_some(5);
        let forward = steps.after(step);
        let keep = Keep::build()
            .messages(&self.messages)
            .back(steps.before(step))
            .forward(forward)
            .done();
        let certificate = self
            .facts
            .as_ref()
            .and_then(|facts| Some((facts, facts.certificate().as_ref()?)));
        let body = match (step, certificate, self.cookies.spare().as_deref()) {
            (Step::Trust, Some((facts, certificate)), _) => Trust::build()
                .messages(&self.messages)
                .facts(facts)
                .certificate(certificate)
                .agent(self.req.header("user-agent").unwrap_or_default())
                .done()
                .draw(),
            (Step::Key, _, Some(key)) => {
                let account = self.progress.account().as_deref();
                keep.key(key, account, &self.box_name(), self.now)
            }
            (Step::Passkey, ..) => keep.passkey(self.http()),
            _ => Choose::build()
                .messages(&self.messages)
                .progress(&self.progress)
                .waiting(waiting)
                .fault(fault)
                .name(name)
                .back(steps.before(step))
                .forward(forward)
                .keyed(self.cookies.spare().is_some())
                .done()
                .draw(),
        };
        self.respond(host, status, refresh, body)
    }

    pub(super) fn box_name(&self) -> String {
        self.facts.as_ref().map_or_else(
            || self.messages.t("wizard.boxName.fallback"),
            |facts| facts.name().clone(),
        )
    }

    pub(super) fn respond(
        self,
        host: &mut dyn Host,
        status: u16,
        refresh: Option<u32>,
        body: Html,
    ) -> Response {
        let no_tpm = self.progress.account().is_some()
            && Scene::runs_without_tpm(
                self.ask(host, "GET", "/api/options", None).value().as_ref(),
            );
        let scene = Scene::build()
            .messages(&self.messages)
            .step(self.progress.step())
            .steps(self.steps())
            .no_tpm(no_tpm)
            .done();
        let page = scene.page(
            host,
            self.cookies.prefs(),
            refresh,
            body,
            self.moved,
            &self.toasts,
        );
        web::page(status, page).header("set-cookie", &self.progress.cookie())
    }
}
