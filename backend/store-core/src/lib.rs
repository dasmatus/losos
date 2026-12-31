//! The Store as data: its catalogues and shelves, the templates of its services, and what an install writes.
//! Nothing here does I/O.
#![no_std]

extern crate alloc;

mod accounts;
mod address;
mod admin_act;
mod curated;
mod curated_mcps;
mod curated_skills;
mod frontmatter;
mod gathered;
mod install_request;
mod installed;
mod item;
mod kept;
mod launch;
mod listed_service;
mod own_compose;
mod package;
mod page;
mod refusal;
mod registry;
mod share;
mod share_request;
mod shelf;
mod skill_source;
mod state;
mod taken;
pub mod templates;
mod text;
mod ts_text;
mod values;

pub use accounts::{Accounts, Declined, ServiceList, Sides, Unavailable};
pub use address::{CatalogueUrl, LocalOnly};
pub use admin_act::AdminAct;
pub use curated::Named;
pub use curated_mcps::CuratedMcp;
pub use curated_skills::CuratedSkill;
pub use frontmatter::Frontmatter;
pub use gathered::Gathered;
pub use install_request::{InstallRequest, InstallTarget};
pub use installed::{NewInstall, StoreInstalled, StoreInstalledList, StoreRemoval};
pub use item::{StoreItem, StoreKind, StoreList};
pub use kept::{Kept, Look, Shown};
pub use launch::{Launch, Runtime};
pub use listed_service::{ListedService, Start};
pub use own_compose::OwnCompose;
pub use page::Ports;
pub use refusal::{Forbidden, Invalid, Missing};
pub use registry::{Registry, RegistryFile};
pub use share::{NewShare, StoreShare, StoreShareList};
pub use share_request::{ShareMode, ShareRequest};
pub use shelf::{Shelf, SkillRules, Wire};
pub use skill_source::SkillSource;
pub use state::State;
pub use taken::{Taken, ToolServer};
pub use text::Text;
