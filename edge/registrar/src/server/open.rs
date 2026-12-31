//! The edge's state for the API, put together: the keys made on the first
//! start (the gateway's, the terminal's, the manage page's, ECH's) and the
//! stores ([`super::stores`]) around the registry.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use miette::{IntoDiagnostic, Result, WrapErr};
use tokio::sync::{Mutex, Notify, Semaphore};

use super::{
    llm, manage, storage, vm, AppState, Discovery, Secondary, TenantCache, GITHUB_TIMEOUT,
    MAX_INFLIGHT,
};
use crate::action::Action;
use crate::exit::Exit;
use crate::gateway::Gateway;
use crate::opts::ServeOpts;
use crate::pool::Pool;
use crate::registry::Registry;
use crate::relay::Enrolment;
use crate::secondary::Peers;
use crate::t3code::T3Code;

impl AppState {
    /// Everything the API serves from, opened around `reg`.
    pub(super) async fn open(opts: ServeOpts, reg: Arc<Registry>) -> Result<AppState> {
        // In the order the edge has always opened them, so the first
        // failure it reports is the same.
        let market = Self::open_market(&opts).await?;
        let onramp = Self::open_onramp(&opts).await?;
        let inference = Self::open_inference(&opts).await?;
        let gateway = Self::open_gateway(&opts)?;
        let (domains, doh) = Self::open_domains(&opts).await?;
        let routes = Self::open_route_table(&opts, domains.is_some()).await?;
        let calls_relay = Self::open_calls_relay(&opts)?;
        let manage = Self::open_manage(&opts)?;
        let operator = Self::open_operator(&opts)?;
        let ci = Self::open_ci(&opts).await?;
        let tang = Self::open_tang(&opts).await?;
        let ech = Self::open_ech(&opts)?;
        let t3code = opts.t3code().as_ref().map(T3Code::open).transpose()?;
        let opts_secondary = opts.secondary().clone();
        let pool = Pool::beside(Path::new(opts.registry_path()));
        Ok(AppState {
            reg,
            pool: Arc::new(pool),
            notify: Arc::new(Notify::new()),
            tenants: Arc::new(TenantCache::default()),
            limiter: Arc::new(Semaphore::new(MAX_INFLIGHT)),
            last_shed: Arc::new(std::sync::Mutex::new(None)),
            failover: Arc::default(),
            market,
            onramp,
            inference,
            chats: llm::chats(),
            gateway,
            push_lock: Arc::new(Mutex::new(())),
            http: reqwest::Client::builder()
                .timeout(GITHUB_TIMEOUT)
                .user_agent(concat!("losos-registrar/", env!("CARGO_PKG_VERSION")))
                .build()
                .into_diagnostic()
                .wrap_err("build the HTTP client")?,
            domains,
            doh,
            enrolment: opts
                .enrol_dir()
                .as_deref()
                .map(|dir| Arc::new(Enrolment::new(dir))),
            enrolled: Arc::new(TenantCache::default()),
            exit: opts.exit().clone().map(Exit::new),
            routes,
            passes: Arc::new(std::sync::Mutex::new(HashMap::new())),
            transfers: Arc::new(Semaphore::new(vm::MAX_TRANSFERS)),
            storage: Arc::new(
                storage::Door::new()
                    .into_diagnostic()
                    .wrap_err("build the storage client")?,
            ),
            operator,
            manage,
            calls_relay,
            ci,
            tang,
            secondary: opts_secondary.map(|opts| {
                Arc::new(Secondary {
                    opts,
                    peers: Peers::default(),
                    conflicts: std::sync::Mutex::new(HashSet::new()),
                })
            }),
            main: Arc::new(std::sync::Mutex::new(BTreeMap::new())),
            hub: Arc::new(std::sync::Mutex::new(None)),
            discovery: Discovery::default(),
            ech,
            t3code: t3code.map(Arc::new),
            sign_in: opts
                .sign_in()
                .clone()
                .map(|sign_in| Arc::new(crate::sign_in::SignIn::new(sign_in))),
            opts: Arc::new(opts),
        })
    }

    /// Opened before the API accepts: the edge key is made here on the first
    /// start if the file is missing, so the private half never travels.
    fn open_gateway(opts: &ServeOpts) -> Result<Option<Arc<Gateway>>> {
        Ok(match opts.gateway() {
            Some(g) => Some(Arc::new(
                Gateway::open(g.clone()).wrap_err("open the gateway's edge key")?,
            )),
            None => None,
        })
    }

    /// The calls relay, its certificate made here so `GET /calls/relay` can
    /// name it before `serve` binds the relay.
    fn open_calls_relay(opts: &ServeOpts) -> Result<Option<Arc<crate::calls_relay::Relay>>> {
        Ok(match opts.calls_relay() {
            Some(c) => Some(Arc::new(crate::calls_relay::Relay::new(c.clone())?)),
            None => None,
        })
    }

    /// The manage page's key, made on the first start like the terminal's.
    fn open_manage(opts: &ServeOpts) -> Result<Option<Arc<manage::Manage>>> {
        Ok(match opts.manage() {
            None => None,
            Some(_) if opts.official_cluster().is_some() => {
                return Err(miette::miette!(
                    "--manage-key-file and --official-cluster: an official edge never manages boxes"
                ))
            }
            Some(m) => Some(Arc::new(manage::Manage::load(m)?)),
        })
    }

    /// Opened before the API accepts: the key is made on the first start,
    /// and a seeded key that does not parse stops the edge here.
    fn open_operator(opts: &ServeOpts) -> Result<Option<Arc<crate::operator::Operator>>> {
        Ok(match opts.operator() {
            None => None,
            Some(o) => {
                let hostname =
                    std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap_or_default();
                let op = crate::operator::Operator::open(o, hostname.trim())?;
                tracing::info!(
                    target: Action::Authenticate.target(),
                    "terminal access ready: key {}, {} seeded key(s){}",
                    op.host().fingerprint(),
                    op.ring().keys().len(),
                    if op.can_seal() { "" } else { ", no seal script" }
                );
                Some(Arc::new(op))
            }
        })
    }

    /// Made on the first start like the manage key, so the zone's first
    /// render already carries it.
    fn open_ech(opts: &ServeOpts) -> Result<Option<Arc<crate::ech::EchKey>>> {
        Ok(match opts.ech() {
            None => None,
            Some(e) => Some(Arc::new(crate::ech::load_or_make(
                Path::new(e.key_file()),
                e.public_name(),
            )?)),
        })
    }
}
