//! The book's matches and the people on the box as one ranked list.

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::vcard::Contact;

use super::{Folded, Matches, Neighbour, Ranked, Suggestion, Want};

impl Suggestion {
    /// A contact of the caller's own address book.
    #[must_use]
    pub fn contact(id: &str, contact: &Contact, photo: Option<String>) -> Self {
        let filled = |text: &String| (!text.is_empty()).then(|| text.clone());
        Self::build()
            .key(format!("contact:{id}"))
            .source("contact".into())
            .name(contact.name().clone())
            .picture(photo)
            .emails(contact.emails().iter().map(|e| e.value().clone()).collect())
            .matrix_id(filled(contact.matrix()))
            .mesh_address(filled(contact.mesh()))
            .contact_id(Some(id.into()))
            .account(None)
            .box_name(None)
            .done()
    }
}

impl Neighbour {
    fn fits(&self, want: Want) -> bool {
        if want == Want::Repos {
            return self.account().is_some();
        }
        // Only LosOS Repos knows what to do with a person of another box
        // who is in no address book.
        if self.box_name().is_some() {
            return false;
        }
        match want {
            Want::Any | Want::Box => true,
            Want::Matrix => self.matrix_id().is_some(),
            Want::Email => self.email().is_some(),
            // Sharing with someone on the same box is LosOS Cloud's own
            // share, not a mesh address.
            Want::Mesh | Want::Repos => false,
        }
    }

    /// This person as a picker offers them, if `query` finds them.
    fn ranked(&self, query: &Folded) -> Option<Ranked> {
        let shown = match self.display_name().trim() {
            "" => self.name().as_str(),
            display => display,
        };
        let email = self.email().as_deref().unwrap_or("");
        let matrix = self.matrix_id().as_deref().unwrap_or("");
        let elsewhere = self.box_name().as_deref();
        let rank = query.rank(&[shown, self.name(), email, matrix, elsewhere.unwrap_or("")])?;
        let (source, id) = match elsewhere {
            Some(server) => ("mesh", format!("{}@{server}", self.name())),
            None => ("box", self.name().clone()),
        };
        Some(Ranked::new(
            rank,
            Suggestion::build()
                .key(format!("{source}:{id}"))
                .source(source.into())
                .name(shown.into())
                .picture(self.picture().clone())
                .emails(self.email().iter().cloned().collect())
                .matrix_id(self.matrix_id().clone())
                .mesh_address(None)
                .contact_id(None)
                .account(self.account().clone())
                .box_name(self.box_name().clone())
                .done(),
        ))
    }
}

impl Matches {
    /// The people a picker offers for `query`: these matches and `neighbours`
    /// but `me`, who is on this box, best match first, at most `limit` (1 to 50).
    /// A contact who is also on the box (by Matrix ID) is offered once.
    #[must_use]
    pub fn suggest(
        self,
        neighbours: &[Neighbour],
        me: &str,
        query: &str,
        want: Want,
        limit: usize,
    ) -> Vec<Suggestion> {
        let query = Folded::of(query.trim());
        let known: BTreeSet<String> = self.known_matrix_ids().iter().cloned().collect();
        let is_known = |person: &Neighbour| {
            person
                .matrix_id()
                .as_deref()
                .is_some_and(|id| known.contains(id))
        };
        let mut ranked = self.into_matches();
        ranked.extend(
            neighbours
                .iter()
                .filter(|person| person.box_name().is_some() || *person.name() != me)
                .filter(|person| want.skips_the_book() || !is_known(person))
                .filter(|person| person.fits(want))
                .filter_map(|person| person.ranked(&query)),
        );
        ranked.sort_by(|left, right| {
            let (one, other) = (left.suggestion(), right.suggestion());
            left.rank()
                .cmp(&right.rank())
                .then_with(|| Folded::of(one.name()).cmp(&Folded::of(other.name())))
                .then_with(|| one.key().cmp(other.key()))
        });
        ranked
            .into_iter()
            .take(limit.clamp(1, 50))
            .map(|found| found.suggestion().clone())
            .collect()
    }
}
