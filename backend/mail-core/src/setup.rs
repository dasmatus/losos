//! LosOS Mail's server settings, written into Stalwart over JMAP.
//!
//! Everything Stalwart is set to is an object in its own registry, and a
//! [`Plan`] says what those objects should be. [`Plan::apply`] sends what
//! differs, so applying it twice changes nothing the second time.

mod account;
mod apply;
mod calls;
mod changes;
mod found;
mod legacy;
mod plan;

pub use account::{Account, Domain};
pub use calls::Calls;
pub use found::Found;
pub use legacy::Legacy;
pub use plan::{Entry, Plan};
