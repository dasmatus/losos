//! Which labels a change puts on an issue and takes off it.

use super::records::Change;
use alloc::vec::Vec;

/// The label ids to add and to take off, in the order to do it.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct LabelSteps {
    added: Vec<i64>,
    removed: Vec<i64>,
}

impl LabelSteps {
    /// What `change` does to an issue that has the labels `current`.
    #[must_use]
    pub fn of(change: &Change, current: &[i64]) -> LabelSteps {
        let mut want: Vec<i64> = change.labels().clone().unwrap_or_else(|| current.to_vec());
        for label in change.add_labels() {
            if !want.contains(label) {
                want.push(*label);
            }
        }
        want.retain(|label| !change.remove_labels().contains(label));
        let removed = current
            .iter()
            .copied()
            .filter(|label| !want.contains(label))
            .collect();
        want.retain(|label| !current.contains(label));
        LabelSteps {
            added: want,
            removed,
        }
    }
}

#[cfg(test)]
mod tests;
