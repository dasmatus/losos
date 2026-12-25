//! A repository's wiki: what its pages are called, which of them a request
//! means, what a save changes, and what the directory, a page and a search
//! answer with. Reading and writing the wiki's repository is the caller's.

mod name;
mod overview;
mod page_view;
mod pages;
mod picture;
#[cfg(test)]
mod sample;
mod save;
mod search;
mod site;
mod text;

pub use name::PageName;
pub use overview::Overview;
pub use page_view::PageView;
pub use pages::{Frame, Page, Pages};
pub use picture::Picture;
pub use save::{Planned, Save};
pub use search::Search;
pub use site::Site;
pub use text::PageText;
