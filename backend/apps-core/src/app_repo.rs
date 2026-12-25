//! Each of the owner's apps as a private repository on LosOS Repos: its
//! name ([`RepoName`]), the files and messages of a commit ([`Version`]),
//! how a pushed version reads ([`Pushed`]), where the two sides stand
//! ([`Plan`]) and what the app's page says of it ([`RepoState`]).

mod kept;
mod meta;
mod plan;
mod pushed;
mod repo_name;
mod state;
mod version;

pub use kept::Kept;
pub use meta::Meta;
pub use plan::Plan;
pub use pushed::Pushed;
pub use repo_name::RepoName;
pub use state::RepoState;
pub use version::Version;

#[cfg(test)]
mod tests;
