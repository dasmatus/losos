//! A repository as the API is asked for it: making and finding one,
//! changing it, whom it is shared with, and how it is shown.

mod asked_visibility;
mod checks;
mod collaborator;
mod editing;
mod listing;
mod making;
mod managing;
#[cfg(test)]
pub(crate) mod sample;
mod view;

pub(crate) use asked_visibility::AskedVisibility;
pub use checks::Checks;
pub use collaborator::CollaboratorAsk;
pub use editing::EditRepo;
pub use listing::{RepoSearch, Repos};
pub use making::{EnsureRepo, FirstCommit, NewRepo};
pub use managing::Managing;
pub use view::{Origin, RepoView};
