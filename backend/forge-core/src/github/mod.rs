//! What an import from GitHub reads: the repository's address, the paths of
//! GitHub's API and the records it answers with, as LosOS Repos keeps them.

mod asked;
mod check;
mod listed;
mod page;
mod person;
mod progress;
mod pull;
mod records;
mod reviewed;
mod source;

pub use asked::NewImport;
pub use check::{Check, CheckRuns, Marks};
pub use listed::Listed;
pub use page::Page;
pub use person::Person;
pub use progress::{Phase, Progress, Trouble};
pub use pull::Pull;
pub use records::{About, Entry, Label, Line, Said};
pub use reviewed::Reviewed;
pub use source::Source;
