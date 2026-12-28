//! The order a list of issues comes back in.

use super::Filter;
use crate::tracker::records::Ticket;
use crate::tracker::Priority;

impl Filter {
    /// Put `list` in the asked order. The manual order is the board's and
    /// the backlog's; the others break ties by the manual order too.
    pub fn sort(&self, list: &mut [Ticket]) {
        let manual = |a: &Ticket, b: &Ticket| {
            a.sort()
                .partial_cmp(&b.sort())
                .unwrap_or(core::cmp::Ordering::Equal)
                .then(b.id().cmp(&a.id()))
        };
        match self.sort.as_deref() {
            Some("priority") => list.sort_by(|a, b| {
                Priority::rank(a.priority())
                    .cmp(&Priority::rank(b.priority()))
                    .then_with(|| manual(a, b))
            }),
            Some("updated") => {
                list.sort_by(|a, b| b.updated().cmp(a.updated()).then_with(|| manual(a, b)));
            }
            Some("created") => {
                list.sort_by(|a, b| b.created().cmp(a.created()).then_with(|| manual(a, b)));
            }
            Some("due") => list.sort_by(|a, b| match (a.due(), b.due()) {
                (Some(x), Some(y)) => x.cmp(y).then_with(|| manual(a, b)),
                (Some(_), None) => core::cmp::Ordering::Less,
                (None, Some(_)) => core::cmp::Ordering::Greater,
                (None, None) => manual(a, b),
            }),
            _ => list.sort_by(manual),
        }
    }
}
