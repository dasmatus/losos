//! The rules of a person's profile: a picture, a banner, a colour, their
//! pronouns, a line about themselves, and the page they make of it. The
//! caller decodes the pictures and keeps the files.

mod accent;
mod crop;
mod details;
mod document;
mod format;
mod kind;
mod limit;
mod line;
mod page;
mod page_change;
mod part;
mod profile;
mod stored;
#[cfg(test)]
mod tests;

pub use accent::{Accent, AccentChange};
pub use crop::Crop;
pub use details::Details;
pub use document::{Document, Replaced, Taken};
pub use format::Format;
pub use kind::Kind;
pub use limit::Limit;
pub use line::Line;
pub use page::{Accolade, Page, Showcase, Words};
pub use page_change::PageChange;
pub use part::Part;
pub use profile::Profile;
pub use stored::Stored;
