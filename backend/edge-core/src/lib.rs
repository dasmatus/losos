//! What a LosOS box concludes about edges: the browse, the gates, the pause rule, the path file.
//!
//! Pure rules only. The sockets, the subprocesses and the files are lososd's
//! (`backend/src/io_backend.rs`), and which edge to use is `losos-edge-path`'s.
#![no_std]

extern crate alloc;
#[cfg(test)]
#[macro_use]
extern crate std;

mod advert;
mod browse;
mod changes;
mod discovery;
mod domain;
mod drive;
mod edge_only;
mod edgeless;
mod gates;
mod health;
mod joining;
mod ledger;
mod left;
mod limits;
mod manage;
mod market;
mod mesh_name;
mod path_env;
mod pause;
mod public_tls;
mod reach;
mod refusals;
mod units;
mod varlink;

pub use advert::Resolved;
pub use browse::{Instance, Lan, Present};
pub use changes::{Change, Changes, GatewayAdmin, What};
pub use discovery::Discovery;
pub use domain::DomainCheck;
pub use drive::Drive;
pub use edge_only::{EdgeOnly, EdgeOnlyRefused};
pub use edgeless::Edgeless;
pub use gates::Gate;
pub use health::Health;
pub use joining::{EdgeAnswer, Joining};
pub use ledger::{DisabledGateway, Ledger};
pub use left::Left;
pub use limits::{Limit, Wait};
pub use manage::{Manager, NotManageable};
pub use market::{MarketGate, OfficialEdgeRequired};
pub use mesh_name::{MeshName, MeshNotReady, StockName};
pub use path_env::PathEnv;
pub use pause::{OutageClock, RebuildNow, SharingNow, SharingStep};
pub use public_tls::{PublicTls, TlsSeen};
pub use reach::{ClusterNotInReach, HeldByDomain, PathNotInReach, PathNotUsable, Reach};
pub use refusals::{EdgeRequired, EdgelessRefusal, ManagedByEdge};
pub use units::Units;
pub use varlink::{Varlink, VarlinkReply};

#[cfg(test)]
mod tests;
