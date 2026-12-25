//! The steps of an install as the screen names them.

use alloc::vec;
use alloc::vec::Vec;

/// One step of the install as the screen names it: what it is while it
/// waits, and what it says while it runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    pub todo: &'static str,
    pub doing: &'static str,
}

impl Step {
    #[must_use]
    pub fn download() -> Step {
        Step {
            todo: "Download LosOS",
            doing: "Downloading LosOS",
        }
    }

    #[must_use]
    pub fn disks() -> Step {
        Step {
            todo: "Erase and encrypt the disks",
            doing: "Erasing and encrypting the disks",
        }
    }

    #[must_use]
    pub fn mesh() -> Step {
        Step {
            todo: "Read the mesh's configuration",
            doing: "Reading the mesh's configuration",
        }
    }

    #[must_use]
    pub fn seal() -> Step {
        Step {
            todo: "Seal the disk key to the TPM chip",
            doing: "Sealing the disk key to the TPM chip",
        }
    }

    #[must_use]
    pub fn system() -> Step {
        Step {
            todo: "Install the system",
            doing: "Installing the system",
        }
    }

    #[must_use]
    pub fn finish() -> Step {
        Step {
            todo: "Finish",
            doing: "Finishing",
        }
    }

    // The small actions between two steps (writing the target file, the
    // keyfile, the bind mount) belong to the step that follows them, since
    // they prepare it; the ones after the last step belong to the last step.
    /// The plan's steps, and for each action the step it belongs to. `opened`
    /// holds, for each action in order, the step it opens, if any.
    #[must_use]
    pub fn assign(opened: &[Option<Step>]) -> (Vec<Step>, Vec<usize>) {
        let list: Vec<Step> = opened.iter().copied().flatten().collect();
        let mut owner = vec![0; opened.len()];
        let mut next = list.len();
        for (action, opens) in owner.iter_mut().zip(opened).rev() {
            if opens.is_some() {
                next -= 1;
                *action = next;
            } else {
                *action = next.min(list.len().saturating_sub(1));
            }
        }
        (list, owner)
    }
}

#[cfg(test)]
mod tests {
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
}
