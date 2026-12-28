//! People from other boxes, known by their chat address
//! (`@eva:kitchenbox.local`). They bring an OpenID token their own box gave
//! them, and this box asks their homeserver whose it is. The answer names
//! the person, and only a person of that same server: a server cannot vouch
//! for someone on another.

mod address;
mod certificate;
mod exchange;
mod federation;
mod session;

pub use address::{PersonId, ServerName};
pub use certificate::Certificate;
pub use exchange::Exchange;
pub use federation::{AskError, Federation};
pub use session::NewSession;
