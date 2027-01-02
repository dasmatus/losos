//! What an import from GitLab reads, and how it becomes the records
//! GitHub's are kept as.

mod approval;
mod issue;
mod merge_request;
mod numbers;
mod page;
mod status;
mod talk;

pub use approval::Approvals;
pub use issue::Issue;
pub use merge_request::{Detail, MergeRequest};
pub use numbers::{Numbered, Numbers};
pub use page::Page;
pub use status::Status;
pub use talk::{Discussion, Note};
