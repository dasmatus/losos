//! The book's matches and the people on the box as one ranked list.

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::vec::Vec;

use super::{Folded, Matches, Neighbour, Ranked, Suggestion, Want};

impl Neighbour {
    fn fits(&self, want: Want) -> bool {
        match want {
            Want::Any | Want::Box => true,
            Want::Matrix => self.matrix_id().is_some(),
            Want::Email => self.email().is_some(),
            // Sharing with someone on the same box is LosOS Cloud's own
            // share, not a mesh address.
            Want::Mesh => false,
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
        let rank = query.rank(&[shown, self.name(), email, matrix])?;
        Some(Ranked::new(
            rank,
            Suggestion::build()
                .key(format!("box:{}", self.name()))
                .source("box".into())
                .name(shown.into())
                .picture(self.picture().clone())
                .emails(self.email().iter().cloned().collect())
                .matrix_id(self.matrix_id().clone())
                .mesh_address(None)
                .contact_id(None)
                .done(),
        ))
    }
}

impl Matches {
    /// The people a picker offers for `query`: these matches and the people
    /// on this box but `me`, best match first, at most `limit` (1 to 50).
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
        let known: BTreeSet<alloc::string::String> =
            self.known_matrix_ids().iter().cloned().collect();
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
                .filter(|person| *person.name() != me && (want == Want::Box || !is_known(person)))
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
