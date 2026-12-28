//! The log reader (`losos-logs`): the journal of the box's services for
//! Settings › Logs, so nobody has to sign in to the box to see why
//! something failed.
//!
//! It runs apart from lososd, as its own user in the `systemd-journal`
//! group, on a Unix socket only nginx and root may open
//! (`modules/log-reader.nix`), so the page keeps answering while lososd
//! is down or restarting, which is when it is needed most. Reading the
//! journal, hiding secrets before anything else sees a line, the unit
//! list and the JSON and text routes are `losos-logs` from
//! losos-project/common. It asks lososd who is signed in with [`lososd`]
//! when lososd answers. [`server`] is the HTTP side and LosOS's sign-in.

pub mod graph;
pub mod lososd;
pub mod server;
