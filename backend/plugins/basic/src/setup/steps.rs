//! Which of the steps this box and browser have (useActiveSteps.ts).

use super::progress::Step;
use alloc::vec::Vec;

#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub(crate) struct Steps {
    /// There is a certificate to trust, and the page is not on https yet.
    trust: bool,
    /// This browser has the spare key to show, or will.
    key: bool,
}

impl Steps {
    pub(crate) fn active(self) -> Vec<Step> {
        Step::all()
            .into_iter()
            .filter(|step| match step {
                Step::Trust => self.trust,
                Step::Key => self.key,
                _ => true,
            })
            .collect()
    }

    pub(crate) fn place(self, step: Step) -> usize {
        self.active()
            .iter()
            .position(|found| *found == step)
            .unwrap_or_default()
    }

    pub(crate) fn before(self, step: Step) -> Option<Step> {
        let place = self.place(step).checked_sub(1)?;
        self.active().get(place).copied()
    }

    pub(crate) fn after(self, step: Step) -> Step {
        let next = self.active().get(self.place(step) + 1).copied();
        next.unwrap_or(Step::Finish)
    }

    /// `asked`, or the step nearest to it: nothing past the password before
    /// it is set, and no step this box does not have.
    pub(crate) fn settle(self, asked: Step, claimed: bool) -> Step {
        let past = !matches!(asked, Step::Trust | Step::Password);
        if past && !claimed {
            return Step::Password;
        }
        if self.active().contains(&asked) {
            return asked;
        }
        if asked == Step::Trust {
            Step::Password
        } else {
            Step::Passkey
        }
    }
}
