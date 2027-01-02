//! What an import from GitHub reads: the paths of GitHub's API and the
//! records it answers with. Forgejo and Gitea answer with the same records;
//! the other sites' are made into them.

mod check;
mod page;
mod person;
mod pull;
mod records;
mod reviewed;
mod written;

pub use check::{Check, CheckRuns, Marks};
pub use page::Page;
pub use person::Person;
pub use pull::{Home, Pull, Tip};
pub use records::{Entry, Label, Line, Said};
pub use reviewed::Reviewed;
pub use written::Written;
