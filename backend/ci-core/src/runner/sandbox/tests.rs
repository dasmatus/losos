use super::{Exit, State};

#[test]
fn a_cancelled_step_is_not_one_that_ran_too_long() {
    assert_eq!(Exit::early(true, true), Some(Exit::Stopped));
    assert_eq!(Exit::early(false, true), Some(Exit::TimedOut));
    assert_eq!(Exit::early(false, false), None);
    assert_eq!(Exit::Stopped.outcome(), State::Cancelled);
    assert_eq!(Exit::TimedOut.outcome(), State::Failure);
}

#[test]
fn a_code_beside_a_step_is_read() {
    assert_eq!(Exit::written("3\n"), Exit::Code(3));
    assert_eq!(Exit::written("0").complaint(), None);
    assert_eq!(Exit::written(""), Exit::Code(-1));
}
