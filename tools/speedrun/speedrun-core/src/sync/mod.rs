//! What to send: reachability, ancestry and transfer plans over a
//! [`crate::store::Store`].
//!
//! Files: `reach` walks what a commit or tree reaches, `history`
//! answers ancestry, `plan` decides what a receiver lacks.

mod history;
mod plan;
mod reach;

pub use history::*;
pub use plan::*;
pub use reach::*;
