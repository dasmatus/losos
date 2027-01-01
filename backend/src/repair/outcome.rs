//! Waiting until it is known whether a change helped.

use std::time::Duration;

use losos_repair_core::Kind;
use losos_states::State;

use super::job::Job;
use super::OnBox;

/// The waiting, in looks.
#[derive(Clone, Copy)]
enum Look {
    /// Seconds between two.
    Every = 15,
    /// An image can take long to fetch: 45 minutes.
    Most = 180,
    /// Good ones in a row before the service counts as repaired: two
    /// minutes, in which one that keeps stopping shows it.
    Good = 8,
}

impl OnBox {
    /// Waits until the start with the old settings is over.
    pub(super) fn is_settled(&self, kind: Kind, id: &str) -> bool {
        (0..Look::Most as u32).any(|_| {
            let is_over = self.job(kind, id) != Job::Busy;
            if !is_over {
                std::thread::sleep(Duration::from_secs(Look::Every as u64));
            }
            is_over
        })
    }

    pub(super) fn has_worked(&self, kind: Kind, id: &str) -> bool {
        let mut good = 0;
        for _ in 0..Look::Most as u32 {
            std::thread::sleep(Duration::from_secs(Look::Every as u64));
            match self.job(kind, id) {
                Job::Busy => {
                    good = 0;
                    continue;
                }
                Job::Failed => return false,
                Job::Worked => {}
            }
            let rows = self.api().services();
            let row = rows.iter().find(|row| row.kind() == kind && row.id() == id);
            match row.map(super::own_api::Row::state) {
                Some(State::Running) => good += 1,
                Some(State::Failed) => return false,
                _ => good = 0,
            }
            if good >= Look::Good as u32 {
                return true;
            }
        }
        false
    }
}
