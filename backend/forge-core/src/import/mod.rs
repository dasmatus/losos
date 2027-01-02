//! Bringing repositories over from other forges: which one an address
//! names, what its API is asked, how its answers become records of LosOS
//! Repos and how far an import is. The records of GitHub, which Forgejo and
//! Gitea answer with too, are in [`crate::github`], the others beside it.

mod about;
mod address;
mod asked;
mod listed;
mod moment;
mod owner;
mod progress;
mod question;
mod source;
mod token;

pub use about::About;
pub use address::Address;
pub use asked::{NewImport, NewImports};
pub use listed::Listed;
pub use moment::Moment;
pub use owner::{Group, Person, Whose};
pub use progress::{Phase, Progress, Trouble};
pub use question::{Asked, Question};
pub use source::{Site, Source};
pub use token::Token;
