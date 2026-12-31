//! New PCs, installed over the network the way DHCP hands out addresses. The
//! edge broadcasts [`Discover`]; each box that hears it prepares the install
//! image and answers with an [`Offer`]. A PC that boots from the network asks
//! the edge and gets the image. It installs with the [`Lease`] at once when its
//! disks are empty, and once an admin accepted it when they hold data.

mod mac;
mod networks;
mod offer;
mod offers;
mod pc;
mod pcs;
mod script;

pub use mac::Mac;
pub use networks::Networks;
pub use offer::{Discover, Image, Lease, Offer};
pub use offers::Offers;
pub use pc::{Pc, Seen};
pub use pcs::{Handed, Pcs};
pub use script::Script;

#[cfg(test)]
mod tests;
