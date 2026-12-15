//! Crate error types.
//!
//! One `thiserror` enum per subsystem, connected with `#[from]` so `?`
//! crosses boundaries without manual `map_err`. The binary's `main` and the
//! thin reconciler orchestration (see `server::run` / `reconcile_once`)
//! aggregate errors via `miette::Report` — these enums implement
//! `miette::Diagnostic` (empty impls, below) so `?` converts them into a
//! `Report` and `.context()`/`.with_context()` can wrap them. Library code and
//! the HTTP boundary use the concrete enums defined here.
//!
//! At the HTTP handler boundary we never `?`-propagate a raw error into a 500:
//! [`ApiError`] maps each variant to a status code via [`ApiError::status`],
//! and — because every route is reachable from the public internet through
//! Traefik's `register.<domain>` router — the *body* is a fixed string per
//! status. Server-side detail (paths, parse positions, port ranges) goes to
//! the log via [`ApiError::into_response`], never to the caller.

use std::borrow::Cow;
use std::io;

use axum::http::StatusCode;

use crate::action::Action;
use crate::domains::DomainError;
use crate::market::MarketError;
use crate::onramp::OnrampError;

/// Registry-layer failures: persistence IO, JSON parse, or the tunnel port
/// range being exhausted (no free port for a new tenant).
///
/// `PortRangeExhausted` replaces an earlier `0`-sentinel return from port
/// allocation — "no free port" is now unrepresentable as a success.
#[derive(Debug, thiserror::Error)]
pub enum RegistryError {
    /// A filesystem operation on the registry store failed.
    #[error("registry io: {0}")]
    Io(#[from] io::Error),
    /// The on-disk registry was not valid JSON / did not match the schema.
    #[error("registry parse: {0}")]
    Serde(#[from] serde_json::Error),
    /// Every port in the configured range is already assigned.
    #[error("tunnel port range {lo}-{hi} exhausted")]
    PortRangeExhausted { lo: u16, hi: u16 },
    /// Another tenant already holds the hostname a tenant asked for.
    #[error("{hostname} is held by {holder}")]
    HostnameTaken { hostname: String, holder: String },
}

/// The HTTP handler boundary error. Each variant maps to a status code; see
/// [`ApiError::status`]. Handlers return `Result<_, ApiError>` and use `?` —
/// the `#[from]` impls convert `io::Error`, `serde_json::Error`, and
/// [`RegistryError`] automatically.
#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    /// Unknown appliance id, or a token that did not constant-time-match.
    #[error("unauthorized")]
    Unauthorized,
    /// A tenant tried to register a hostname other than its whitelisted one.
    #[error("hostname not permitted for this id")]
    HostnameForbidden,
    /// Heartbeat for an id the registry no longer knows — caller should
    /// re-register.
    #[error("unknown appliance; re-register")]
    UnknownAppliance,
    /// An authenticated tenant asked to join the mesh cluster without
    /// `losos.edgeGateway.tenants.<id>.cluster` set. Mesh membership is a second,
    /// narrower whitelist than proxy membership: the master-proxy tunnel only
    /// forwards HTTP to one box, whereas a mesh node runs a kubelet on the
    /// edge's cluster. Enrolling every proxy tenant by default would hand that
    /// out to boxes the operator only ever meant to publish a website for.
    #[error("cluster enrolment not permitted for this id")]
    ClusterForbidden,
    /// An authenticated tenant posted `/relay` without
    /// `losos.edgeGateway.tenants.<id>.relayZone`. Relaying is a fourth, separate
    /// bit: a tenant that may publish its own site may not vouch for others.
    #[error("relaying not permitted for this id")]
    RelayForbidden,
    /// A spoke listed more boxes than one spoke may relay.
    #[error("too many boxes in one relay; at most 64")]
    RelayTooMany,
    /// A join asked for a node name other than the caller's own appliance id.
    /// This is what makes the handler's stale-node delete safe: the node object
    /// it removes is always the caller's own, so a tenant cannot evict a
    /// neighbour's node from the mesh by naming it.
    #[error("node name must equal the appliance id")]
    NodeNameForbidden,
    /// A join reached an edge started without `--mesh-agent-token-file` /
    /// `--mesh-server-addr`, or whose agent token file is unusable. The route
    /// exists unconditionally so the master-proxy half needs no second binary,
    /// but an edge with `losos.edgeGateway.cluster.enable = false` has no node token
    /// to hand out.
    #[error("mesh enrolment not configured on this edge")]
    MeshUnconfigured,
    /// A window a caller supplied is not `HH:MM`. Rejected rather than clamped:
    /// a silently-corrected window is a box that contributes compute at an hour
    /// its owner never agreed to.
    #[error("window_start and window_end must be HH:MM, 00:00-23:59")]
    InvalidWindow,
    /// The mesh apiserver could not be reached, or refused the stale-node
    /// cleanup. The payload names the URL and status for the log; the caller
    /// gets a constant (see [`ApiError::public_body`]).
    #[error("mesh apiserver: {0}")]
    KubeApi(String),
    /// A market route failed; see [`MarketError`] for the variants and
    /// [`ApiError::status`] for their statuses.
    #[error(transparent)]
    Market(#[from] MarketError),
    /// A custom-domain route failed; see [`DomainError`].
    #[error(transparent)]
    Domains(#[from] DomainError),
    /// Buying USDC at Binance failed; see [`OnrampError`].
    #[error(transparent)]
    Onramp(#[from] OnrampError),
    /// The edge as a way out; see [`crate::exit::ExitError`].
    #[error(transparent)]
    Exit(#[from] crate::exit::ExitError),
    /// A filesystem operation backing a request failed (token/tenants read).
    #[error(transparent)]
    Io(#[from] io::Error),
    /// The tenants whitelist did not parse as JSON.
    #[error(transparent)]
    Serde(#[from] serde_json::Error),
    /// A registry mutation failed (port exhaustion or persist failure).
    #[error(transparent)]
    Registry(#[from] RegistryError),
}

// `miette::Diagnostic` has no required methods (every method is
// default-implemented), so an empty impl is all it takes to let these enums
// flow through `?` and `.context()` into a `miette::Report` (which only has
// `From<E: Diagnostic>` — there is no blanket `impl Diagnostic for E: Error`).
// Without these impls the reconciler orchestration, which returns
// `miette::Result`, could not convert `ApiError`/`RegistryError` via `?`.
impl miette::Diagnostic for ApiError {}
impl miette::Diagnostic for RegistryError {}

impl ApiError {
    /// Map this error to the HTTP status the handler should return.
    ///
    /// Auth/forbidden/not-found are precise; IO and serde are server faults
    /// (500); a registry fault is treated as the service being temporarily
    /// unavailable (503) — port exhaustion is "retry later", and a persist
    /// failure likewise means the registry could not commit the change.
    #[must_use]
    pub fn status(&self) -> StatusCode {
        match self {
            ApiError::Unauthorized => StatusCode::UNAUTHORIZED,
            ApiError::HostnameForbidden
            | ApiError::ClusterForbidden
            | ApiError::RelayForbidden
            | ApiError::NodeNameForbidden => StatusCode::FORBIDDEN,
            ApiError::UnknownAppliance => StatusCode::NOT_FOUND,
            ApiError::InvalidWindow | ApiError::RelayTooMany => StatusCode::BAD_REQUEST,
            ApiError::Market(e) => match e {
                MarketError::Unconfigured => StatusCode::SERVICE_UNAVAILABLE,
                MarketError::Forbidden => StatusCode::FORBIDDEN,
                MarketError::Invalid(_) | MarketError::BadSignature => StatusCode::BAD_REQUEST,
                MarketError::NotFound => StatusCode::NOT_FOUND,
                MarketError::Conflict(_) => StatusCode::CONFLICT,
                MarketError::Stripe(_) => StatusCode::BAD_GATEWAY,
                MarketError::Store(_) => StatusCode::INTERNAL_SERVER_ERROR,
                MarketError::PaymentRequired(_) => StatusCode::PAYMENT_REQUIRED,
                MarketError::Busy(_) => StatusCode::TOO_MANY_REQUESTS,
                MarketError::Unavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            },
            ApiError::Domains(e) => match e {
                DomainError::Unconfigured => StatusCode::SERVICE_UNAVAILABLE,
                DomainError::Invalid(_) => StatusCode::BAD_REQUEST,
                DomainError::Conflict(_) => StatusCode::CONFLICT,
                DomainError::NotFound => StatusCode::NOT_FOUND,
                DomainError::Store(_) => StatusCode::INTERNAL_SERVER_ERROR,
            },
            ApiError::Exit(e) => match e {
                crate::exit::ExitError::Unconfigured => StatusCode::FORBIDDEN,
                crate::exit::ExitError::Invalid(_) => StatusCode::BAD_REQUEST,
                crate::exit::ExitError::Full => StatusCode::SERVICE_UNAVAILABLE,
                crate::exit::ExitError::Store(_) => StatusCode::INTERNAL_SERVER_ERROR,
            },
            ApiError::Onramp(e) => match e {
                OnrampError::Unconfigured => StatusCode::SERVICE_UNAVAILABLE,
                OnrampError::Invalid(_) | OnrampError::BadSignature => StatusCode::BAD_REQUEST,
                OnrampError::NotFound => StatusCode::NOT_FOUND,
                OnrampError::Busy(_) => StatusCode::TOO_MANY_REQUESTS,
                OnrampError::Declined(_) => StatusCode::CONFLICT,
                OnrampError::Upstream(_) => StatusCode::BAD_GATEWAY,
                OnrampError::Store(_) => StatusCode::INTERNAL_SERVER_ERROR,
            },
            ApiError::Io(_) | ApiError::Serde(_) => StatusCode::INTERNAL_SERVER_ERROR,
            ApiError::Registry(RegistryError::HostnameTaken { .. }) => StatusCode::CONFLICT,
            ApiError::Registry(_) | ApiError::MeshUnconfigured | ApiError::KubeApi(_) => {
                StatusCode::SERVICE_UNAVAILABLE
            }
        }
    }

    /// The response body for this error — a fixed string, never the rendered
    /// error.
    ///
    /// The client-fault variants carry no server state, so their own
    /// `#[error(...)]` text is safe and useful. The server-fault variants wrap
    /// an `io::Error`/`serde_json::Error` whose message names the path that
    /// failed or the byte offset that would not parse; on an
    /// internet-reachable route that is free reconnaissance, so the caller
    /// gets a constant and the operator gets the detail in the log.
    #[must_use]
    fn public_body(&self) -> Cow<'static, str> {
        match self {
            ApiError::Unauthorized
            | ApiError::HostnameForbidden
            | ApiError::UnknownAppliance
            | ApiError::ClusterForbidden
            | ApiError::RelayForbidden
            | ApiError::NodeNameForbidden
            | ApiError::MeshUnconfigured
            | ApiError::RelayTooMany
            | ApiError::InvalidWindow => Cow::Owned(self.to_string()),
            ApiError::Io(_) | ApiError::Serde(_) => Cow::Borrowed("internal error"),
            ApiError::Market(e) => match e {
                MarketError::Unconfigured
                | MarketError::Forbidden
                | MarketError::Invalid(_)
                | MarketError::NotFound
                | MarketError::Conflict(_)
                | MarketError::PaymentRequired(_)
                | MarketError::Busy(_)
                | MarketError::Unavailable(_)
                | MarketError::BadSignature => Cow::Owned(e.to_string()),
                // The payload names the Stripe endpoint and its error text.
                MarketError::Stripe(_) => {
                    Cow::Borrowed("payment provider unavailable; retry later")
                }
                MarketError::Store(_) => Cow::Borrowed("internal error"),
            },
            ApiError::Domains(e) => match e {
                DomainError::Store(_) => Cow::Borrowed("internal error"),
                _ => Cow::Owned(e.to_string()),
            },
            ApiError::Onramp(e) => match e {
                // The payload names Binance's endpoint and status.
                OnrampError::Upstream(_) => Cow::Borrowed("Binance unavailable; retry later"),
                OnrampError::Store(_) => Cow::Borrowed("internal error"),
                _ => Cow::Owned(e.to_string()),
            },
            ApiError::Exit(e) => match e {
                crate::exit::ExitError::Store(_) => Cow::Borrowed("internal error"),
                _ => Cow::Owned(e.to_string()),
            },
            // Which tenant holds the name stays in the log.
            ApiError::Registry(RegistryError::HostnameTaken { .. }) => {
                Cow::Borrowed("that hostname belongs to another box")
            }
            ApiError::Registry(_) => Cow::Borrowed("registry unavailable; retry later"),
            // Deliberately *not* `self.to_string()`: the payload carries the
            // apiserver URL and the status it returned, which tells an
            // unauthenticated prober how the edge's control plane is addressed.
            ApiError::KubeApi(_) => Cow::Borrowed("mesh control plane unavailable; retry later"),
        }
    }
}

impl axum::response::IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        match &self {
            ApiError::Registry(RegistryError::HostnameTaken { .. }) => {
                tracing::warn!(target: Action::Register.target(), "registration refused: {self}");
            }
            ApiError::Io(_) | ApiError::Serde(_) | ApiError::Registry(_) => {
                tracing::error!(target: Action::Serve.target(), "request failed: {self}");
            }
            // The two mesh server-side faults log at error under the join
            // target: both mean an operator has to do something (place the
            // agent token file, or fix the apiserver credentials), and both
            // are invisible to the caller, who only ever sees a 503.
            ApiError::MeshUnconfigured | ApiError::KubeApi(_) => {
                tracing::error!(target: Action::Join.target(), "join failed: {self}");
            }
            ApiError::Market(MarketError::Stripe(_) | MarketError::Store(_)) => {
                tracing::error!(target: Action::Market.target(), "market request failed: {self}");
            }
            ApiError::Market(_) => {
                tracing::warn!(target: Action::Market.target(), "market request rejected: {self}");
            }
            ApiError::Onramp(OnrampError::Upstream(_) | OnrampError::Store(_)) => {
                tracing::error!(target: Action::Market.target(), "onramp request failed: {self}");
            }
            ApiError::Onramp(_) => {
                tracing::warn!(target: Action::Market.target(), "onramp request rejected: {self}");
            }
            ApiError::Domains(DomainError::Store(_)) => {
                tracing::error!(target: Action::Domains.target(), "domain request failed: {self}");
            }
            ApiError::Domains(_) => {
                tracing::debug!(target: Action::Domains.target(), "domain request rejected: {self}");
            }
            ApiError::Exit(crate::exit::ExitError::Store(_)) => {
                tracing::error!(target: Action::Exit.target(), "exit request failed: {self}");
            }
            ApiError::Exit(_) => {
                tracing::debug!(target: Action::Exit.target(), "exit request rejected: {self}");
            }
            ApiError::ClusterForbidden | ApiError::NodeNameForbidden | ApiError::InvalidWindow => {
                tracing::warn!(target: Action::Join.target(), "join rejected: {self}");
            }
            ApiError::Unauthorized
            | ApiError::HostnameForbidden
            | ApiError::RelayForbidden
            | ApiError::RelayTooMany
            | ApiError::UnknownAppliance => {
                tracing::debug!(target: Action::Serve.target(), "request rejected: {self}");
            }
        }
        (self.status(), self.public_body().into_owned()).into_response()
    }
}
