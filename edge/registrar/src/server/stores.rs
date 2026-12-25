//! The stores the edge opens before its API accepts: each one a file on
//! disk that, unreadable, stops the edge rather than serving it forgotten.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use miette::{miette, Context, IntoDiagnostic, Result};

use super::{AppState, RouteTable};
use crate::action::Action;
use crate::domains::{Doh, Domains};
use crate::market::Market;
use crate::onramp::Onramp;
use crate::opts::ServeOpts;
use crate::routes::{Bindings, PassKey, TableFile};

impl AppState {
    /// Opened before the API accepts: an unreadable `market.json` stops the
    /// edge from starting rather than serving a market that has forgotten who
    /// paid for what.
    pub(super) async fn open_market(opts: &ServeOpts) -> Result<Option<Arc<Market>>> {
        Ok(match opts.market() {
            Some(m) => Some(Arc::new(
                Market::open((**m).clone())
                    .await
                    .map_err(|e| miette!("open market store: {e}"))?,
            )),
            None => None,
        })
    }

    /// The Binance onramp's store, when the edge has a partner.
    pub(super) async fn open_onramp(opts: &ServeOpts) -> Result<Option<Arc<Onramp>>> {
        Ok(match opts.onramp() {
            Some(o) => Some(Arc::new(
                Onramp::open(o.clone())
                    .await
                    .map_err(|e| miette!("open the onramp store: {e}"))?,
            )),
            None => None,
        })
    }

    /// The model catalogue; it needs the market, which pays for it.
    pub(super) async fn open_inference(
        opts: &ServeOpts,
    ) -> Result<Option<Arc<crate::inference::Inference>>> {
        Ok(match opts.inference() {
            None => None,
            Some(i) => {
                if opts.market().is_none() {
                    return Err(miette!(
                        "--inference-models needs the market (--market-usdc): models are paid for through it"
                    ));
                }
                let state_file = Path::new(opts.registry_path()).with_file_name("inference.json");
                let heads = Arc::new(crate::inference::SystemdHeads::new(i));
                Some(Arc::new(
                    crate::inference::Inference::open(
                        i.clone(),
                        opts.port_range(),
                        state_file,
                        heads,
                    )
                    .await
                    .map_err(|e| miette!("open the model catalogue: {e}"))?,
                ))
            }
        })
    }

    /// Opened before the API accepts, like the market: an unreadable
    /// `domains.json` stops the edge rather than dropping every live domain.
    pub(super) async fn open_domains(
        opts: &ServeOpts,
    ) -> Result<(Option<Arc<Domains>>, Option<Doh>)> {
        Ok(match opts.domains() {
            Some(d) => (
                Some(Arc::new(
                    Domains::open((**d).clone())
                        .await
                        .map_err(|e| miette!("open domains store: {e}"))?,
                )),
                Some(
                    Doh::new(d.doh_url())
                        .into_diagnostic()
                        .wrap_err("build the DNS-over-HTTPS client")?,
                ),
            ),
            None => (None, None),
        })
    }

    /// The custom domains' route table, kept only by an edge that serves a zone.
    pub(super) async fn open_route_table(
        opts: &ServeOpts,
        has_domains: bool,
    ) -> Result<Option<Arc<RouteTable>>> {
        Ok(match opts.routes() {
            None => None,
            Some(_) if !has_domains => {
                return Err(miette!(
                    "--relay-routes needs --dns-zone: only an edge that routes custom domains keeps the route table"
                ))
            }
            Some(r) => {
                let file = PathBuf::from(r.table_file());
                let bindings = TableFile::load_bindings(&file).await.unwrap_or_else(|e| {
                    tracing::warn!(
                        target: Action::Relay.target(),
                        "route table {}: {e}; starting empty, spokes refill it on their next /relay",
                        file.display(),
                    );
                    Bindings::default()
                });
                Some(Arc::new(RouteTable {
                    file,
                    key: PassKey::load_or_create(Path::new(r.pass_key_file()))
                        .await
                        .into_diagnostic()
                        .with_context(|| format!("relay pass key {}", r.pass_key_file()))?,
                    bindings: std::sync::Mutex::new(bindings),
                    last: std::sync::Mutex::new(BTreeMap::new()),
                }))
            }
        })
    }

    /// Mesh CI's queue.
    pub(super) async fn open_ci(opts: &ServeOpts) -> Result<Option<Arc<crate::ci::Ci>>> {
        Ok(match opts.ci_dir() {
            None => None,
            Some(dir) => Some(Arc::new(
                crate::ci::Ci::open(Path::new(dir))
                    .await
                    .into_diagnostic()
                    .wrap_err("open the CI queue")?,
            )),
        })
    }

    /// The Tang key directory.
    pub(super) async fn open_tang(opts: &ServeOpts) -> Result<Option<Arc<crate::tang::Tang>>> {
        Ok(match opts.tang() {
            None => None,
            Some(t) => Some(Arc::new(
                crate::tang::Tang::open(t.clone())
                    .await
                    .into_diagnostic()
                    .wrap_err("open the Tang key directory")?,
            )),
        })
    }
}
