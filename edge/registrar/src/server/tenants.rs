//! The tenants a reconcile pass renders: the whitelisted boxes the registry
//! knows, and the boxes relayed through a whitelisted spoke, each with the
//! token read from its file.

use std::collections::HashMap;

use super::{token_fault, AppState, TenantEntry};
use crate::action::Action;
use crate::config::TenantView;
use crate::relay;

/// What a pass found among the registry's boxes.
#[derive(Default, losos_fields::Fields)]
#[fields(get, take(live))]
pub(super) struct Tenants {
    /// The boxes to route, with their tokens.
    live: Vec<TenantView>,
    /// Ids the whitelist no longer has, to deregister.
    stale: Vec<String>,
    /// Boxes whose registry hostname disagrees with the whitelist's.
    rehome: Vec<(String, String)>,
}

impl Tenants {
    /// The whitelisted boxes among `views`, with their tokens.
    pub(super) async fn direct(
        views: &[TenantView],
        tenants: &HashMap<String, TenantEntry>,
    ) -> Self {
        let mut out = Self::default();
        for v in views {
            // Tenants removed from the whitelist are dropped here and pruned
            // from the registry so their tunnel service + Traefik router
            // disappear.
            let Some(entry) = tenants.get(v.id()) else {
                out.stale.push(v.id().clone());
                continue;
            };
            let hostname = entry.hostname.trim();
            if hostname.is_empty() {
                tracing::error!(
                    target: Action::Reconcile.target(),
                    "skipping tenant {}: whitelist hostname is empty",
                    v.id(),
                );
                continue;
            }
            if hostname != *v.hostname() {
                tracing::warn!(
                    target: Action::Reconcile.target(),
                    "tenant {}: registry hostname {:?} disagrees with the whitelist's {hostname:?}; the whitelist wins",
                    v.id(),
                    v.hostname(),
                );
                out.rehome.push((v.id().clone(), hostname.to_string()));
            }
            // The on-disk secret is the single source of truth for the token,
            // so it is read here rather than carried through the registry.
            let token = match tokio::fs::read_to_string(&entry.token_file).await {
                Ok(content) => content,
                Err(e) => {
                    tracing::warn!(
                        target: Action::Reconcile.target(),
                        "skipping tenant {}: cannot read token file {}: {e}",
                        v.id(),
                        entry.token_file,
                    );
                    continue;
                }
            };
            let token = token.trim();
            if let Some(fault) = token_fault(token) {
                tracing::error!(
                    target: Action::Reconcile.target(),
                    "skipping tenant {}: token file {} is {fault}",
                    v.id(),
                    entry.token_file,
                );
                continue;
            }
            out.live.push(
                TenantView::build()
                    .id(v.id().clone())
                    .hostname(hostname.to_string())
                    .tunnel_port(v.tunnel_port())
                    .token(token.to_string())
                    .llm_port(None)
                    .serve_port(None)
                    .rented(Vec::new())
                    .tls(v.tls().clone())
                    .done(),
            );
        }
        out
    }

    /// The relayed half (`crate::relay`): a `<spoke>.<box>` tenant stays
    /// only while its spoke is still whitelisted with a relay zone the
    /// hostname fits, rendered with the *spoke's* token. The zone is checked
    /// on every tick so narrowing or removing it takes effect at once.
    pub(super) async fn add_relayed(
        &mut self,
        st: &AppState,
        tenants: &HashMap<String, TenantEntry>,
    ) {
        let mut spoke_tokens: HashMap<String, Option<String>> = HashMap::new();
        for r in st.reg.relayed().await {
            let fits = tenants.get(r.via()).and_then(|spoke| {
                spoke
                    .relay_zone
                    .as_deref()
                    .filter(|zone| relay::hostname_in_zone(r.hostname(), zone))
                    .map(|_| spoke)
            });
            let Some(spoke) = fits else {
                tracing::info!(
                    target: Action::Reconcile.target(),
                    "dropping relayed {}: its spoke {} no longer relays {}",
                    r.key(),
                    r.via(),
                    r.hostname(),
                );
                self.stale.push(r.key().clone());
                continue;
            };
            let token = if let Some(cached) = spoke_tokens.get(r.via()) {
                cached.clone()
            } else {
                let read = Self::spoke_token(r.via(), spoke).await;
                spoke_tokens.insert(r.via().clone(), read.clone());
                read
            };
            let Some(token) = token else {
                continue;
            };
            self.live.push(
                TenantView::build()
                    .id(r.key().clone())
                    .hostname(r.hostname().clone())
                    .tunnel_port(r.tunnel_port())
                    .token(token)
                    .llm_port(None)
                    .serve_port(None)
                    .rented(Vec::new())
                    .tls(r.into_tls())
                    .done(),
            );
        }
    }

    /// The token of spoke `via`, or `None` (logged) when its file cannot be
    /// read or holds no usable token.
    async fn spoke_token(via: &str, spoke: &TenantEntry) -> Option<String> {
        match tokio::fs::read_to_string(&spoke.token_file).await {
            Ok(content) => match token_fault(content.trim()) {
                None => Some(content.trim().to_string()),
                Some(fault) => {
                    tracing::error!(
                        target: Action::Reconcile.target(),
                        "skipping every box of spoke {via}: token file {} is {fault}",
                        spoke.token_file,
                    );
                    None
                }
            },
            Err(e) => {
                tracing::warn!(
                    target: Action::Reconcile.target(),
                    "skipping every box of spoke {via}: cannot read token file {}: {e}",
                    spoke.token_file,
                );
                None
            }
        }
    }
}
