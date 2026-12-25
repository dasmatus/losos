use super::*;
use alloc::vec;

#[test]
fn a_change_adds_and_takes_off_only_what_differs() {
    let change = Change::default()
        .with_add_labels(vec![2, 3])
        .with_remove_labels(vec![1]);
    let steps = LabelSteps::of(&change, &[1, 2]);
    assert_eq!((steps.added, steps.removed), (vec![3], vec![1]));
}

#[test]
fn a_whole_set_replaces_what_was_there() {
    let change = Change::default().with_labels(Some(vec![4]));
    let steps = LabelSteps::of(&change, &[1, 4]);
    assert_eq!((steps.added.len(), steps.removed), (0, vec![1]));
    let steps = LabelSteps::of(&Change::default(), &[1]);
    assert_eq!((steps.added.len(), steps.removed.len()), (0, 0));
}
