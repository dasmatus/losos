//! What second factors mean for each person: the marks lososd keeps in the
//! people file, which LosOS Login reads at every request.

use super::{reasons, Factors, Login};
use crate::people::{Listed, LOCKED, TWO_FACTOR};
use std::collections::BTreeMap;

impl Login {
    /// `name`'s second factors to show; none while they cannot be read.
    pub fn factors(&self, name: &str) -> Factors {
        self.store.factors(name).unwrap_or_default()
    }

    /// The marks of everyone in `people` at `now`.
    ///
    /// # Errors
    /// When the second factors cannot be read: the marks must then stay, as
    /// a person without theirs is let in with a password alone.
    pub(crate) fn marks(
        &self,
        people: &[Listed],
        now: u64,
    ) -> anyhow::Result<BTreeMap<String, Vec<&'static str>>> {
        let rules = self.rules();
        let mut marks = BTreeMap::new();
        for person in people {
            let factors = self.store.factors(&person.name)?;
            let set_at = self.password_set(&person.name, now);
            let mut want = Vec::new();
            if factors.any() {
                want.push(TWO_FACTOR);
            }
            if !reasons(rules, &factors, set_at, now).is_empty() {
                want.push(LOCKED);
            }
            marks.insert(person.name.clone(), want);
        }
        Ok(marks)
    }
}
