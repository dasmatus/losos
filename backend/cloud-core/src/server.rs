//! Which part of the cloud answers a request, by its method and path.

mod client;
mod door;
mod redirect;

pub use client::{ClientAsk, Thumbnail};
pub use door::{Door, Open};
pub use redirect::Redirect;
