//! The people pickers of Mail, Chat and LosOS Contacts: the caller's
//! contacts and the people on this box, best match first
//! (`GET /api/contacts/suggest`).
//!
//! The contacts themselves live in LosOS Cloud's address books
//! ([`crate::cloud::contacts`], served to phones over `CardDAV` and to the
//! Contacts page over GraphQL). lososd asks LosOS Cloud for the book's
//! matches over its socket, as the person ([`Book`]), and adds the people
//! on the box it knows from LosOS Login, chat and mail. A box person who
//! is also a contact (by Matrix ID) is offered once, as the contact.

mod book;

pub use book::Book;
pub use losos_documents_core::contacts::Neighbour;
