//! Legacy Office documents on their way into native LosOS formats.
//!
//! The rules: which parts of a package matter and in what order, how much may
//! be read, and the one HTML document the browser converts from. Opening the
//! package and reading its entries is the caller's.

mod budget;
mod error;
mod escape;
mod format;
mod limits;
mod markup;
mod media;
mod native;
mod paths;
mod selection;
mod xml;

pub use budget::{Budget, Entry};
pub use error::ImportError;
pub use format::{Format, Page, Source};
pub use limits::ImportLimits;
pub use native::Native;
pub use selection::{PreparedOffice, Selection};
