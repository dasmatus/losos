//! What the installer medium's boot screen shows while the install runs under
//! it. The Plymouth theme (modules/splash/losos.script) draws a panel of rows
//! under the salmon; this module builds those rows and `installer_io.rs` sends
//! them. Screens: firmware menu, steps, network wait, and how it ended.

mod ending;
mod firmware;
mod offer;
mod progress;
mod row;
mod sending;
mod step;
mod text;

pub use ending::Ending;
pub use firmware::FirmwareMenu;
pub use offer::Offer;
pub use progress::Progress;
pub use row::Row;
pub use sending::Sending;
pub use step::Step;
