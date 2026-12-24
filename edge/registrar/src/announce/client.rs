//! The announce loop's two calls, `/register` and `/heartbeat`: one
//! request each, its answer logged and kept.

use losos_edge_graph::Who;
use miette::{Context, IntoDiagnostic};
use serde::Serialize;
use tracing::{error, info, warn};

use super::requests::{HeartbeatReq, RegisterReq};
use super::{CONNECT_TIMEOUT, REQUEST_TIMEOUT};
use crate::action::Action;
use crate::edge_client::{Answered, EdgeClient, Unanswered};
use crate::idle;
use crate::opts::AnnounceOpts;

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
}

impl<'a> Announcer<'a> {
    pub(super) async fn new(opts: &'a AnnounceOpts) -> miette::Result<Announcer<'a>> {
        let base = opts.registrar_url.trim_end_matches('/');
        // `https_only` refuses to follow a redirect that would downgrade the
        // token to cleartext. It is conditional on the configured scheme because
        // the VM test dials the registrar's loopback API over plain HTTP with no
        // Traefik in front; forcing it unconditionally would break that path
        // rather than secure it. In production `losos.edgeGateway.registrarUrl` is
        // `https://register.<domain>`, so this is on.
        let https_only = base.starts_with("https://");
        if !https_only {
            warn!(
                target: Action::Announce.target(),
                "registrar URL {base} is not https; the appliance token crosses the network in cleartext",
            );
        }
        let client = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .connect_timeout(CONNECT_TIMEOUT)
            // Identifies the appliance side in the edge's access log; an
            // unlabelled client is indistinguishable from a scanner.
            .user_agent(concat!("losos-registrar/", env!("CARGO_PKG_VERSION")))
            .https_only(https_only)
            .build()
            .into_diagnostic()
            .context("build HTTP client")?;

        let token = tokio::fs::read_to_string(&opts.token_file)
            .await
            .into_diagnostic()
            .with_context(|| format!("read token file {}", opts.token_file))?;
        let token = token.trim().to_string();
        if token.is_empty() {
            warn!(
                target: Action::Announce.target(),
                "token file {} is empty; the edge will reject every request",
                opts.token_file,
            );
        }

        Ok(Announcer {
            opts,
            client: EdgeClient::new(client),
            token,
            base: base.to_string(),
            owner: idle::OwnerMeter::new(),
        })
    }

    async fn post(&self, path: &str, body: &impl Serialize) -> Result<Answered, Unanswered> {
        let who = Who {
            appliance_id: &self.opts.appliance_id,
            token: &self.token,
        };
        self.client.post(&self.base, path, body, who).await
    }

    /// Register this box; whether the edge took it.
    pub(super) async fn register(&self, pass: Option<&str>) -> bool {
        let req = RegisterReq {
            appliance_id: &self.opts.appliance_id,
            token: &self.token,
            hostname: &self.opts.hostname,
            relay_pass: pass,
        };
        match self.post("/register", &req).await {
            Ok(r) if r.status.is_success() => {
                info!(
                    target: Action::Register.target(),
                    "registered {} -> {}",
                    self.opts.appliance_id,
                    self.opts.hostname,
                );
                true
            }
            Ok(r) => {
                error!(
                    target: Action::Register.target(),
                    "register rejected: {}",
                    r.status,
                );
                if r.status == reqwest::StatusCode::CONFLICT {
                    super::refused(self.opts.refused_file.as_deref(), &self.opts.hostname).await;
                }
                false
            }
            Err(e) => {
                error!(target: Action::Register.target(), "register error: {e}");
                false
            }
        }
    }

    /// One heartbeat, with this box's state as it is now.
    pub(super) async fn heartbeat(&self, pass: Option<&str>) -> Beat {
        // Measured per heartbeat: the whole value of this bit is that it is
        // current.
        let idle = self.owner.is_idle(self.opts.idle_load_threshold);
        let req = HeartbeatReq {
            appliance_id: &self.opts.appliance_id,
            token: &self.token,
            idle,
            relay_pass: pass,
            managed: match self.opts.managed_file.as_deref() {
                Some(file) => tokio::fs::try_exists(file).await.unwrap_or(false),
                None => false,
            },
            llm_mib: super::read_lend(self.opts.llm_lend_file.as_deref()).await,
            tls: crate::passthrough::read_ready(self.opts.tls_ready_file.as_deref()).await,
            load: crate::hive_beat::HiveBeat::load(),
            hive: crate::hive_beat::HiveBeat::hive(self.opts.hive_file.as_deref()).await,
        };
        match self.post("/heartbeat", &req).await {
            Ok(r) if r.status.is_success() => {
                let body = (r.status == reqwest::StatusCode::OK).then_some(&*r.body);
                self.keep_answer(body).await;
                Beat::Taken
            }
            Ok(r) if r.status.as_u16() == 404 => {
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
                    r.status,
                );
                Beat::Failed
            }
            Err(e) => {
                error!(target: Action::Heartbeat.target(), "heartbeat error: {e}");
                Beat::Failed
            }
        }
    }

    /// Keep what the edge's answer names for this box: its Tor and I2P
    /// addresses and its public names, each where the options say.
    async fn keep_answer(&self, body: Option<&str>) {
        if let Some(file) = self.opts.hidden_file.as_deref() {
            if let Err(e) = super::record_hidden(file, body).await {
                warn!(
                    target: Action::Heartbeat.target(),
                    "could not keep this box's Tor and I2P addresses in {file}: {e}",
                );
            }
        }
        crate::hive_beat::HiveBeat::keep_candidates(self.opts.candidates_file.as_deref(), body)
            .await;
        if let Some(file) = self.opts.tls_names_file.as_deref() {
            if let Err(e) = crate::passthrough::record_names(file, body).await {
                warn!(
                    target: Action::Heartbeat.target(),
                    "could not keep this box's public names in {file}: {e}",
                );
            }
        }
    }
}
