//! The announce loop's two calls, `/register` and `/heartbeat`: one
//! request each, its answer logged and kept.

use losos_edge_graph::Who;
use miette::{Context, IntoDiagnostic};
use serde::Serialize;
use tracing::{error, info, warn};

use super::answer::{AnswerFile, Said};
use super::dial::Dialer;
use super::requests::{HeartbeatReq, RegisterReq};
use crate::action::Action;
use crate::edge_client::{Answered, EdgeClient, Unanswered};
use crate::idle;
use crate::opts::AnnounceOpts;

mod standing;

/// What a heartbeat came to.
pub(super) enum Beat {
    /// The edge took it.
    Taken,
    /// The edge does not know this box (its registry was wiped, say).
    Unknown,
    /// Refused, or no answer.
    Failed,
}

/// The client, the token and the edge's address, made once at the start.
pub(super) struct Announcer<'a> {
    opts: &'a AnnounceOpts,
    client: EdgeClient,
    token: String,
    base: String,
    owner: idle::OwnerMeter,
    people: crate::sign_in::People,
    answer: AnswerFile,
}

impl<'a> Announcer<'a> {
    pub(super) async fn new(opts: &'a AnnounceOpts) -> miette::Result<Announcer<'a>> {
        let base = opts.registrar_url().trim_end_matches('/');
        let client = Dialer::client(base)?;

        let token = tokio::fs::read_to_string(opts.token_file())
            .await
            .into_diagnostic()
            .with_context(|| format!("read token file {}", opts.token_file()))?;
        let token = token.trim().to_string();
        if token.is_empty() {
            warn!(
                target: Action::Announce.target(),
                "token file {} is empty; the edge will reject every request",
                opts.token_file(),
            );
        }

        Ok(Announcer {
            opts,
            client: EdgeClient::new(client),
            token,
            base: base.to_string(),
            owner: idle::OwnerMeter::new(),
            people: crate::sign_in::People::default(),
            answer: AnswerFile::default(),
        })
    }

    async fn post(&self, path: &str, body: &impl Serialize) -> Result<Answered, Unanswered> {
        let who = Who::new(self.opts.appliance_id(), &self.token);
        self.client.post(&self.base, path, body, who).await
    }

    /// Register this box; whether the edge took it.
    pub(super) async fn register(&self, pass: Option<&str>) -> bool {
        let req = RegisterReq::build()
            .appliance_id(self.opts.appliance_id())
            .token(&self.token)
            .hostname(self.opts.hostname())
            .relay_pass(pass)
            .done();
        match self.post("/register", &req).await {
            Ok(r) if r.status().is_success() => {
                info!(
                    target: Action::Register.target(),
                    "registered {} -> {}",
                    self.opts.appliance_id(),
                    self.opts.hostname(),
                );
                true
            }
            Ok(r) => {
                error!(
                    target: Action::Register.target(),
                    "register rejected: {}",
                    r.status(),
                );
                self.refused(Some(r.status()));
                if r.status() == reqwest::StatusCode::CONFLICT {
                    super::refused(self.opts.refused_file().as_deref(), self.opts.hostname()).await;
                }
                false
            }
            Err(e) => {
                error!(target: Action::Register.target(), "register error: {e}");
                self.refused(None);
                false
            }
        }
    }

    /// One heartbeat, with this box's state as it is now.
    pub(super) async fn heartbeat(&self, pass: Option<&str>) -> Beat {
        // Measured per heartbeat: the whole value of this bit is that it is
        // current.
        let idle = self.owner.is_idle(self.opts.idle_load_threshold());
        let req = HeartbeatReq::build()
            .appliance_id(self.opts.appliance_id())
            .token(&self.token)
            .idle(idle)
            .relay_pass(pass)
            .managed(self.joined().await)
            .llm_mib(super::read_lend(self.opts.llm_lend_file().as_deref()).await)
            .tls(crate::passthrough::read_ready(self.opts.tls_ready_file().as_deref()).await)
            .load(crate::hive_beat::HiveBeat::load())
            .hive(crate::hive_beat::HiveBeat::hive(self.opts.hive_file().as_deref()).await)
            .sign_in(
                self.people
                    .report(
                        self.opts.people_file().as_deref(),
                        self.opts.lan_name().as_deref(),
                        &self.token,
                    )
                    .await,
            )
            .done();
        match self.post("/heartbeat", &req).await {
            Ok(r) if r.status().is_success() => {
                let body = (r.status() == reqwest::StatusCode::OK).then_some(r.body());
                self.people.heard(body);
                self.keep_answer(body).await;
                self.said(Said::taken(self.opts.registrar_url(), body));
                Beat::Taken
            }
            Ok(r) if r.status().as_u16() == 404 => {
                // Edge forgot us (e.g. registry wiped) — re-enroll next loop.
                warn!(
                    target: Action::Heartbeat.target(),
                    "edge reports unknown; re-registering",
                );
                Beat::Unknown
            }
            Ok(r) => {
                warn!(
                    target: Action::Heartbeat.target(),
                    "heartbeat rejected: {}",
                    r.status(),
                );
                self.refused(Some(r.status()));
                Beat::Failed
            }
            Err(e) => {
                error!(target: Action::Heartbeat.target(), "heartbeat error: {e}");
                self.refused(None);
                Beat::Failed
            }
        }
    }

    /// Keep what the edge's answer names for this box: its Tor and I2P
    /// addresses and its public names, each where the options say.
    async fn keep_answer(&self, body: Option<&str>) {
        if let Some(file) = self.opts.hidden_file().as_deref() {
            if let Err(e) = super::record_hidden(file, body).await {
                warn!(
                    target: Action::Heartbeat.target(),
                    "could not keep this box's Tor and I2P addresses in {file}: {e}",
                );
            }
        }
        crate::hive_beat::HiveBeat::keep_candidates(self.opts.candidates_file().as_deref(), body)
            .await;
        if let Some(file) = self.opts.tls_names_file().as_deref() {
            if let Err(e) = crate::passthrough::record_names(file, body).await {
                warn!(
                    target: Action::Heartbeat.target(),
                    "could not keep this box's public names in {file}: {e}",
                );
            }
        }
    }
}

#[cfg(test)]
mod tests;
