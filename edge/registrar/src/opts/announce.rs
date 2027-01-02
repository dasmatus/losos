//! The flags of `announce`, which modules/proxy.nix passes on a box.

use std::time::Duration;

use miette::Result;

use super::{arg, parse_dur, parse_threshold, req};

/// `announce` options. The appliance reads its token from `token_file`
/// (0600, provisioned out of band, persisted via /var).
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(
    get(
        registrar_url,
        appliance_id,
        hostname,
        token_file,
        idle_load_threshold,
        relay_pass_file,
        managed_file,
        llm_lend_file,
        hidden_file,
        tls_ready_file,
        tls_names_file,
        hive_file,
        candidates_file,
        refused_file,
        answer_file,
        people_file,
        lan_name
    ),
    copy(heartbeat_interval),
    set(
        relay_pass_file,
        managed_file,
        llm_lend_file,
        tls_ready_file,
        hive_file,
        people_file,
        lan_name
    ),
    build
)]
pub struct AnnounceOpts {
    registrar_url: String,
    appliance_id: String,
    hostname: String,
    token_file: String,
    heartbeat_interval: Duration,
    /// One-minute load average per core, below which this box calls itself
    /// idle and lets the mesh schedule onto it inside its compute window
    /// (`crate::idle` says why the default is 0.25, not near zero).
    idle_load_threshold: f64,
    /// `--relay-pass-file`: where lososd keeps the relay pass its official
    /// edge issued (`crate::routes`), re-read on every register and
    /// heartbeat and sent along so a local edge can forward it. Missing or
    /// empty sends none.
    relay_pass_file: Option<String>,
    /// `--managed-file`: lososd's marker that the box joined this
    /// edge, which manages it (present means yes), re-read on every heartbeat.
    managed_file: Option<String>,
    /// `--llm-lend-file`: the MiB this box lends to AI models, as decimal
    /// text, present only while its llama.cpp RPC server runs
    /// (`losos.inference.lend`). Re-read on every heartbeat; missing,
    /// unreadable or not a number lends nothing.
    llm_lend_file: Option<String>,
    /// `--hidden-file`: where to keep the Tor and I2P addresses the edge
    /// made for this box (`crate::hidden`), from each heartbeat's answer.
    /// Removed when the edge makes none.
    hidden_file: Option<String>,
    /// `--tls-ready-file`: the public names this box holds its own
    /// certificate for, one per line (`crate::passthrough`), re-read on every
    /// heartbeat. Present, even empty, asks the edge to pass TLS through;
    /// missing leaves TLS to the edge.
    tls_ready_file: Option<String>,
    /// `--tls-names-file`: where to keep the public names the edge routes to
    /// this box, from each heartbeat's answer, for the certificate unit.
    tls_names_file: Option<String>,
    /// `--hive-file`, `--candidates-file`: hivemind's facts, its standbys (`crate::hive_beat`).
    hive_file: Option<String>,
    candidates_file: Option<String>,
    /// `--refused-file`: the hostname `/register` refused (409), for lososd to draw
    /// another (`backend/src/host_name/clash.rs`).
    refused_file: Option<String>,
    /// `--answer-file`: what the edge last said to this box, for lososd to
    /// join on and for the Mesh page (`crate::announce`, `answer`).
    answer_file: Option<String>,
    /// `--people-file`, `--lan-name`: this box's accounts and its `.local`
    /// name, for the edge's sign-in address (`crate::sign_in`).
    people_file: Option<String>,
    lan_name: Option<String>,
}

impl AnnounceOpts {
    /// # Errors
    /// When a flag the loop cannot do without is missing, or one does not read.
    pub(super) fn from_args(args: &[String]) -> Result<Self> {
        let text = |flag: &str| arg(args, flag).map(str::to_string);
        Ok(Self {
            registrar_url: req(args, "--registrar-url")?.to_string(),
            appliance_id: req(args, "--appliance-id")?.to_string(),
            hostname: req(args, "--hostname")?.to_string(),
            token_file: req(args, "--token-file")?.to_string(),
            heartbeat_interval: parse_dur(arg(args, "--heartbeat-interval").unwrap_or("30s"))?,
            idle_load_threshold: parse_threshold(
                arg(args, "--idle-load-threshold").unwrap_or("0.25"),
            )?,
            relay_pass_file: text("--relay-pass-file"),
            managed_file: text("--managed-file"),
            llm_lend_file: text("--llm-lend-file"),
            hidden_file: text("--hidden-file"),
            tls_ready_file: text("--tls-ready-file"),
            tls_names_file: text("--tls-names-file"),
            hive_file: text("--hive-file"),
            candidates_file: text("--candidates-file"),
            refused_file: text("--refused-file"),
            answer_file: text("--answer-file"),
            people_file: text("--people-file"),
            lan_name: text("--lan-name"),
        })
    }
}
