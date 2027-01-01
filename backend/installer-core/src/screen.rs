//! What the installer medium's boot screen shows while the install runs under
//! it. The Plymouth theme (modules/splash/losos.script) draws a panel of rows
//! under the salmon; this module builds those rows and `installer_io.rs` sends
//! them. Screens: the countdown, steps, network wait, and how it ended.

mod countdown;
mod ending;
mod offer;
mod product;
mod progress;
mod row;
mod sending;
mod step;
mod text;

pub use countdown::Countdown;
pub use ending::Ending;
pub use offer::Offer;
pub use product::Product;
pub use progress::Progress;
pub use row::Row;
pub use sending::Sending;
pub use step::Step;
