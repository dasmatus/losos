//! Schizo mode, the owner's setting that every computer joined to the box
//! takes over: connections go through Tor there, and the box itself leaves
//! the market. Its full form arms a duress code that wipes the computer it
//! is typed on, and then each of the owner's others as it checks in. An
//! order waits as long as that takes.

mod computers;
mod document;
mod duress;
mod market;
mod onion;
mod tor;

pub use computers::{Device, Peer, Policy, Reported, Wipe};
pub use document::Document;
pub use duress::{Duress, DuressLength, Refused};
pub use market::MarketRoute;
pub use onion::Onion;
pub use tor::TorSetting;
