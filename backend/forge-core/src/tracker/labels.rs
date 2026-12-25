//! Which labels a change puts on an issue and takes off it.

use super::records::Change;
use alloc::vec::Vec;

/// The label ids to add and to take off, in the order to do it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelSteps {
    pub added: Vec<i64>,
    pub removed: Vec<i64>,
}

impl LabelSteps {
    /// What `change` does to an issue that has the labels `current`.
    #[must_use]
    pub fn of(change: &Change, current: &[i64]) -> LabelSteps {
        let mut want: Vec<i64> = change.labels.clone().unwrap_or_else(|| current.to_vec());
        for label in &change.add_labels {
            if !want.contains(label) {
                want.push(*label);
            }
        }
        want.retain(|label| !change.remove_labels.contains(label));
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
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn a_change_adds_and_takes_off_only_what_differs() {
        let change = Change {
            add_labels: vec![2, 3],
            remove_labels: vec![1],
            ..Change::default()
        };
        let steps = LabelSteps::of(&change, &[1, 2]);
        assert_eq!((steps.added, steps.removed), (vec![3], vec![1]));
    }

    #[test]
    fn a_whole_set_replaces_what_was_there() {
        let change = Change {
            labels: Some(vec![4]),
            ..Change::default()
        };
        let steps = LabelSteps::of(&change, &[1, 4]);
        assert_eq!((steps.added.len(), steps.removed), (0, vec![1]));
        let steps = LabelSteps::of(&Change::default(), &[1]);
        assert_eq!((steps.added.len(), steps.removed.len()), (0, 0));
    }
}
