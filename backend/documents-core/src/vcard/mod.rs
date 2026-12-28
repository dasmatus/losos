//! vCards in and out of LosOS Contacts: 4.0 (RFC 6350), 3.0 (RFC 2426) and
//! the 2.1 older exports carry. [`Parsed::read`] is lenient, because every
//! exporter bends the format somewhere: what it cannot read it skips.
//! [`Out::write`] writes 3.0, which every phone imports, or 4.0, and
//! [`Out::rewrite`] keeps the lines of a stored card nothing here reads.

mod birthday;
mod bound;
mod card;
mod contact;
mod labels;
mod line;
mod quoted_printable;
mod reach;
mod read;
mod rewrite;
mod text;
mod tidy;
mod unfold;
mod write;

pub use bound::Bound;
pub use card::{Card, Parsed};
pub use contact::{Address, Contact, Labelled, Name};
pub use write::{Out, Version};

#[cfg(test)]
mod tests;
