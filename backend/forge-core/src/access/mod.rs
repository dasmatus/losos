//! Who is calling, and what they may do. A caller is the site administrator
//! (the admin token), a person the box's sign-in named or one of their own
//! tokens, or nobody, who sees public repositories. A person may do what
//! their account may; a token does what its scopes say on top of that, and
//! never more: `write:repository` pushes, `read:repository` clones.

mod address;
mod admin_token;
mod caller;
mod credential;
mod demands;
mod refusal;
mod scopes;
mod sender;
mod token;
mod turned_away;

pub use address::Address;
pub use admin_token::AdminToken;
pub use caller::{Caller, Who};
pub use credential::{Credential, Refused};
pub use refusal::Refusal;
pub use scopes::Scopes;
pub use sender::Sender;
pub use token::{Hex, TokenHash};
