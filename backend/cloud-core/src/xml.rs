//! The XML of `WebDAV`: a small tree for the bodies clients send, what the
//! bodies ask for, and the writer for the answers. Reading the text into
//! the tree is left to the caller's parser.

mod answer;
mod element;
mod markup;
mod name;
mod request;

pub use answer::Response;
pub use element::{Element, XmlError};
pub use markup::Markup;
pub use name::{Name, Namespace};
pub use request::{PropChange, PropRequest};
