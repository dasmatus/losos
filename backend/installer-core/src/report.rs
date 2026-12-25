//! The text of a problem report from the installer medium: where the
//! install stopped, what the tools said, how the person reads the report
//! and what curl is told when they send it.

mod github;
mod medium;
mod page;
mod place;
mod stop;
mod tools;

pub use github::GitHubCall;
pub use medium::Medium;
pub use page::Page;
pub use place::Place;
pub use stop::Stop;
pub use tools::ToolOutput;
