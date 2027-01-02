//! Which of this edge's boxes an account is on (`losos.edgeGateway.signIn`).
//! Each box names its accounts in its heartbeat, as digests keyed by its own
//! token. A person is sent to a box that has their name: the same one each
//! time, unless it is busy. A name no box has gets a box too, so an answer
//! never says whether an account exists. Live state only.

use std::collections::{BTreeSet, HashMap};
use std::sync::{Mutex, PoisonError};

mod digest;
mod home;
mod opts;
mod people;
mod report;

pub use digest::Digest;
pub use home::Home;
pub use opts::SignInOpts;
pub use people::People;
pub use report::Report;

/// What a box said last.
#[derive(Debug, Clone)]
struct Known {
    token: String,
    lan: String,
    people: BTreeSet<String>,
    load: u32,
}

/// The box a person is sent to.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Place {
    /// Its id on this edge.
    id: String,
    /// Its name on the local network, without `.local`.
    lan: String,
}

enum Limit {
    /// Load per core, in hundredths, above which a box is passed over.
    BusyLoad = 150,
}

/// The boxes people can be sent to.
#[derive(Debug, Default)]
pub struct SignIn {
    opts: SignInOpts,
    boxes: Mutex<HashMap<String, Known>>,
}

impl SignIn {
    #[must_use]
    pub fn new(opts: SignInOpts) -> Self {
        Self {
            opts,
            boxes: Mutex::default(),
        }
    }

    /// Whether the box `id` takes part, so it may name its accounts here.
    #[must_use]
    pub fn takes(&self, id: &str) -> bool {
        self.opts.lists(id)
    }

    /// Keep what the box `id` said in a heartbeat its `token` proved. A box
    /// that says nothing, or nothing usable, is forgotten.
    pub fn note(&self, id: &str, token: &str, report: Option<&Report>, load: Option<u32>) {
        let mut boxes = self.boxes.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(report) = report.filter(|said| said.is_sound() && self.takes(id)) else {
            boxes.remove(id);
            return;
        };
        let known = Known {
            token: token.trim().to_string(),
            lan: report.lan().clone(),
            people: report.people().iter().cloned().collect(),
            load: load.unwrap_or(0),
        };
        boxes.insert(id.to_string(), known);
    }

    /// The box for `asked`: an account's name, or `name@box` for one box in
    /// particular. `None` only when no box in `live` takes part.
    #[must_use]
    pub fn find(&self, live: &BTreeSet<String>, asked: &str) -> Option<Place> {
        let boxes = self.boxes.lock().unwrap_or_else(PoisonError::into_inner);
        let here: Vec<(&String, &Known)> =
            boxes.iter().filter(|(id, _)| live.contains(*id)).collect();
        let named = asked.rsplit_once('@').and_then(|(_, label)| {
            here.iter()
                .find(|(_, known)| known.lan.eq_ignore_ascii_case(label.trim()))
        });
        let (id, known) = named.copied().or_else(|| Self::choose(&here, asked))?;
        Some(Place {
            id: id.clone(),
            lan: known.lan.clone(),
        })
    }

    /// The boxes in `live` that take part, by their local names.
    #[must_use]
    pub fn names(&self, live: &BTreeSet<String>) -> BTreeSet<String> {
        let boxes = self.boxes.lock().unwrap_or_else(PoisonError::into_inner);
        boxes
            .iter()
            .filter(|(id, _)| live.contains(*id))
            .map(|(_, known)| known.lan.clone())
            .collect()
    }

    /// Among the boxes that have `name`, or all of them when none does: the
    /// calm one with the highest score, or the least busy when none is calm.
    fn choose<'a>(here: &[(&'a String, &'a Known)], name: &str) -> Option<(&'a String, &'a Known)> {
        let having: Vec<_> = here
            .iter()
            .copied()
            .filter(|(_, known)| known.people.contains(&Digest::account(&known.token, name)))
            .collect();
        let pool = if having.is_empty() {
            here
        } else {
            having.as_slice()
        };
        pool.iter()
            .copied()
            .filter(|(_, known)| known.load <= Limit::BusyLoad as u32)
            .max_by_key(|(id, known)| (Digest::score(&known.token, name), *id))
            .or_else(|| {
                pool.iter()
                    .copied()
                    .min_by_key(|(id, known)| (known.load, *id))
            })
    }
}

#[cfg(test)]
mod tests;
