//! What the installer medium's boot screen shows while `losos-ctl install`
//! runs under it. The rows and the steps' names are losos-installer-core's;
//! here is only which action of the plan opens which step.

use crate::installer::{Extra, Step as PlanStep};
use crate::installer_io::Splash;

pub use losos_installer_core::screen::{Ending, FirmwareMenu, Offer, Progress, Row, Sending, Step};

/// The plan as the screen's steps.
pub struct PlanSteps;

impl PlanSteps {
    /// The step an action opens, for the actions that open one.
    fn opens(action: &PlanStep<Extra>) -> Option<Step> {
        match action {
            PlanStep::FetchConfig(..) => Some(Step::download()),
            PlanStep::Custom(Extra::LayProvision(..)) => Some(Step::mesh()),
            PlanStep::Format(..) => Some(Step::disks()),
            PlanStep::EnrollTpm(..) => Some(Step::seal()),
            PlanStep::Install(..) => Some(Step::system()),
            PlanStep::LayConfig(..) => Some(Step::finish()),
            _ => None,
        }
    }

    /// The plan's steps, and for each action the step it belongs to.
    #[must_use]
    pub fn of(actions: &[PlanStep<Extra>]) -> (Vec<Step>, Vec<usize>) {
        Step::assign(&actions.iter().map(Self::opens).collect::<Vec<_>>())
    }
}

impl Splash {
    /// The install's steps on the panel, with the browser's address.
    pub(crate) fn show_progress(self, progress: &Progress) {
        self.show(&progress.rows(crate::install_watch::Watch::primary_url().as_deref()));
    }
}

#[cfg(test)]
mod tests;
