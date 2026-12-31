//! New PCs over the network, box side. [`disks`] and [`lease`] are the
//! installer's half: what a PC's disks hold, and the settings the edge hands
//! it. [`offer`] is an installed box's: the image it prepares when an edge
//! asks. The rules are `losos_gateway_core::installs`.

mod disks;
mod image;
mod lease;
mod offer;
#[cfg(test)]
mod tests;

pub use disks::Disks;
pub use lease::{LeaseAt, Outcome};
pub use offer::ImageOffer;
