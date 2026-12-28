use super::Step;
use alloc::vec;

#[test]
fn an_action_that_opens_nothing_belongs_to_the_next_step_or_the_last() {
    let (list, owner) = Step::assign(&[
        None,
        Some(Step::download()),
        None,
        Some(Step::disks()),
        None,
    ]);
    assert_eq!(list, vec![Step::download(), Step::disks()]);
    assert_eq!(owner, vec![0, 0, 1, 1, 1]);
}

#[test]
fn a_plan_without_steps_owns_nothing() {
    assert_eq!(Step::assign(&[None, None]), (vec![], vec![0, 0]));
}
