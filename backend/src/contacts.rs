//! The people pickers of Mail, Chat and LosOS Contacts: the caller's
//! contacts and the people on this box, best match first
//! (`GET /api/contacts/suggest`).
//!
//! The contacts themselves live in LosOS Cloud's address books
//! ([`crate::cloud::contacts`], served to phones over `CardDAV` and to the
//! Contacts page under `/cloud/api/contacts/`). lososd asks LosOS Cloud for
//! the book's matches over its socket, as the person
//! ([`crate::pins::CloudRequest::ContactMatches`]), and adds the people on
//! the box it knows from LosOS Login, chat and mail. A box person who is
//! also a contact (by Matrix ID) is offered once, as the contact.

use crate::cloud::contacts::{Matches, Want};
use crate::losos::Losos;
pub use losos_documents_core::contacts::Neighbour;

/// The caller's address books, as LosOS Cloud answers for them.
pub struct Book;

impl Book {
    /// The book's matches for `q`, from LosOS Cloud as `login`. An empty book
    /// when LosOS Cloud does not answer: the people on the box are still
    /// offered.
    pub fn matches(l: &mut impl Losos, login: &str, q: &str, want: Want) -> Matches {
        if want == Want::Box {
            return Matches::default();
        }
        let request = crate::pins::CloudRequest::ContactMatches {
            user: login,
            query: q,
            want: want.word(),
        };
        match l.cloud_request(&request) {
            Ok((200, body)) => serde_json::from_slice(&body).unwrap_or_else(|e| {
                tracing::warn!(error = %e, "LosOS Cloud's contact matches did not read");
                Matches::default()
            }),
            Ok((status, _)) => {
                tracing::warn!(status, "LosOS Cloud refused the contact matches");
                Matches::default()
            }
            Err(e) => {
                tracing::warn!(error = %e, "could not reach LosOS Cloud for contacts");
                Matches::default()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cloud::contacts::{Ranked, Suggestion};

    #[test]
    fn the_book_is_asked_as_the_person_and_a_silent_cloud_is_an_empty_book() {
        let eva = Ranked {
            rank: 0,
            suggestion: Suggestion {
                key: "contact:7".into(),
                source: "contact".into(),
                name: "Eva Nováková".into(),
                picture: None,
                emails: vec![],
                matrix_id: None,
                mesh_address: None,
                contact_id: Some("7".into()),
            },
        };
        let mut fake = crate::fake::FakeLosos::default();
        fake.cloud_answers.push_back((
            200,
            serde_json::to_vec(&Matches {
                matches: vec![eva],
                known_matrix_ids: vec![],
            })
            .unwrap(),
        ));
        let got = Book::matches(&mut fake, "notshared", "eva nov", Want::Email);
        assert_eq!(got.matches.len(), 1);
        assert_eq!(fake.cloud_calls, ["contacts notshared email eva nov"]);
        assert_eq!(
            Book::matches(&mut fake, "notshared", "x", Want::Any),
            Matches::default()
        );
        // "On this box" needs no book.
        assert_eq!(
            Book::matches(&mut fake, "notshared", "", Want::Box),
            Matches::default()
        );
        assert_eq!(fake.cloud_calls.len(), 2);
    }
}
