//! Picking the boxes of a new volume.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use anyhow::ensure;

use crate::placing::{Places, Reach};
use crate::state::About;

impl<Way: Reach> Places<Way> {
    /// Boxes for `copies` copies, each in reach of every other. Paired boxes
    /// come before listed ones, which take only volumes they cannot read.
    pub(crate) fn choose(&self, copies: usize, sealed: bool) -> anyhow::Result<Vec<String>> {
        let mut chosen = vec![self.me()];
        let mut others: Vec<&About> = self
            .others()
            .iter()
            .filter(|about| about.shares())
            .collect();
        others.sort_by_key(|about| {
            let listed = !self.me().paired_with(about);
            (listed, core::cmp::Reverse(about.free()), about.name())
        });
        let fits = |one: &About, other: &About| {
            if sealed {
                one.knows(other)
            } else {
                one.paired_with(other)
            }
        };
        for about in others {
            let known = chosen.iter().all(|one| fits(one, about));
            if known && chosen.len() < copies {
                chosen.push(about);
            }
        }
        let away = if self.away().is_empty() {
            String::new()
        } else {
            format!("; not answering: {}", self.away().join(", "))
        };
        let listed = if sealed {
            " or behind one edge gateway"
        } else {
            ""
        };
        ensure!(
            chosen.len() == copies,
            "{copies} copies need {copies} boxes that are on, share their storage and are all \
             paired with each other{listed}, and only {} can hold one{away}",
            chosen.len()
        );
        Ok(chosen
            .into_iter()
            .map(|about| about.name().clone())
            .collect())
    }
}
