//! Who is calling, and what they may do. A caller is the site administrator
//! (the admin token), a person the box's sign-in named or one of their own
//! tokens, or nobody, who sees public repositories. A person may do what
//! their account may; a token does what its scopes say on top of that, and
//! never more: `write:repository` pushes, `read:repository` clones.

mod address;
mod caller;
mod credential;
mod refusal;
mod scopes;
mod token;

pub use address::Address;
pub use caller::{Caller, Who};
pub use credential::{Credential, Refused};
pub use refusal::Refusal;
pub use scopes::Scopes;
pub use token::{Hex, TokenHash};
