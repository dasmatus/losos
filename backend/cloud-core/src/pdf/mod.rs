//! A LosOS Office document on its way to a PDF: the page that is laid out,
//! its pictures, and the names involved. The document is rendered and the
//! PDF made by the caller.

mod file;
mod page;
mod pictures;

pub use file::{Made, Source};
pub use page::Page;
pub use pictures::Pictures;
