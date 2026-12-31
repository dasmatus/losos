//! Which models are resting, and until when. A model that refuses is left
//! alone for as long as it asks, and nothing is done to get around that.

use alloc::borrow::ToOwned;
use alloc::collections::BTreeMap;
use alloc::string::String;

use serde::{Deserialize, Serialize};

use super::Model;

/// How long a model rests, in seconds.
#[repr(u64)]
#[derive(Debug, Clone, Copy)]
enum Rest {
    /// It gave no answer, or none that could be read.
    Silent = 10 * 60,
    /// Its limit is reached and it named no time.
    Limited = 60 * 60,
    /// The longest a named time is believed.
    Longest = 7 * 24 * 60 * 60,
}

/// The resting models, by id, with the unix time each may be asked again.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Rests(BTreeMap<String, u64>);

impl Rests {
    /// The first model that may be asked at `now`.
    #[must_use]
    pub fn next(&self, now: u64) -> Option<Model> {
        Model::all()
            .into_iter()
            .find(|model| self.until(*model, now).is_none())
    }

    /// When `model` may be asked again, `None` when it may be now.
    #[must_use]
    pub fn until(&self, model: Model, now: u64) -> Option<u64> {
        self.0.get(model.id()).copied().filter(|until| *until > now)
    }

    /// When the first model is back, `None` when one may be asked now.
    #[must_use]
    pub fn first_back(&self, now: u64) -> Option<u64> {
        if self.next(now).is_some() {
            return None;
        }
        Model::all()
            .into_iter()
            .filter_map(|model| self.until(model, now))
            .min()
    }

    /// `model` reached its limit and may be asked again in `wait` seconds.
    pub fn limited(&mut self, model: Model, now: u64, wait: Option<u64>) {
        let wait = wait
            .unwrap_or(Rest::Limited as u64)
            .clamp(1, Rest::Longest as u64);
        self.rest(model, now.saturating_add(wait));
    }

    /// `model` did not answer.
    pub fn silent(&mut self, model: Model, now: u64) {
        self.rest(model, now.saturating_add(Rest::Silent as u64));
    }

    fn rest(&mut self, model: Model, until: u64) {
        self.0.insert(model.id().to_owned(), until);
    }
}
