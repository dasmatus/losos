//! Rented jobs in the ledger: whose they are, the hours they drew from a
//! paid compute order, and the hours given back when they end.

use std::collections::BTreeMap;

use losos_jobs::{Ask, Record};
use serde::{Deserialize, Serialize};

use super::{now_secs, ComputeDraw, Market, MarketError, MarketState, Sharing};

/// How much of the ledger jobs may take.
enum Keep {
    LivePerBuyer,
    /// The newest ended ones that stay after a pass.
    EndedPerBuyer,
    /// All of a buyer's, so that a quick loop cannot outrun the pass.
    AllPerBuyer,
    EndedSeconds,
}

impl Keep {
    fn most(&self) -> u64 {
        match self {
            Self::LivePerBuyer => 20,
            Self::EndedPerBuyer => 50,
            Self::AllPerBuyer => 100,
            Self::EndedSeconds => 30 * 24 * 3600,
        }
    }
}

/// One rented job and what pays for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, edit(record))]
pub struct RentedJob {
    record: Record,
    /// The hours it drew; `None` on its owner's own box, which is free.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    paid: Option<ComputeDraw>,
}

impl RentedJob {
    /// The vCPU-hours it is charged once it has ended; `None` before.
    #[must_use]
    pub fn charged(&self) -> Option<u64> {
        let ended = self.record.ended_at()?;
        let drawn = self.paid.as_ref().map_or(0, ComputeDraw::vcpu_hours);
        Some(self.record.used_vcpu_hours(ended).min(drawn))
    }
}

impl MarketState {
    /// Put an ended job in place of its live record and give the hours it
    /// did not use back to its order. A job that had ended already stays.
    pub(crate) fn settle_job(&mut self, job: RentedJob) {
        let Some(kept) = self.rented.get_mut(job.record.id()) else {
            return;
        };
        if kept.record.outcome().is_some() {
            return;
        }
        if let (Some(draw), Some(charged)) = (&job.paid, job.charged()) {
            if let Some(used) = self.compute_used.get_mut(draw.order_id()) {
                *used = used.saturating_sub(draw.vcpu_hours() - charged);
            }
        }
        *kept = job;
    }

    /// How many jobs of `buyer`'s there are, and how many of them live.
    fn count_jobs_of(&self, buyer: &str) -> (u64, u64) {
        let own = || {
            self.rented
                .values()
                .filter(|job| *job.record.owner() == buyer)
        };
        let live = own().filter(|job| job.record.outcome().is_none()).count();
        (own().count() as u64, live as u64)
    }

    /// The jobs that ended a month ago or before their buyer's newest ones.
    fn old_jobs(&self, now: u64) -> Vec<String> {
        let mut ended: Vec<_> = self
            .rented
            .values()
            .filter_map(|job| Some((job.record.ended_at()?, &job.record)))
            .collect();
        ended.sort_by_key(|&(at, record)| std::cmp::Reverse((at, record.id())));
        let mut newer: BTreeMap<&str, u64> = BTreeMap::new();
        ended.retain(|(at, record)| {
            let seen = newer.entry(record.owner()).or_default();
            *seen += 1;
            *seen > Keep::EndedPerBuyer.most()
                || now.saturating_sub(*at) > Keep::EndedSeconds.most()
        });
        ended
            .iter()
            .map(|(_, record)| record.id().clone())
            .collect()
    }
}

impl Market {
    /// Record a new job of `buyer`'s, in one write with the hours it draws.
    /// A `free` one runs on the buyer's own box.
    ///
    /// # Errors
    /// Too many live jobs, no order that covers it, or a failed write.
    pub async fn take_job(
        &self,
        buyer: &str,
        id: String,
        ask: Ask,
        free: bool,
        sharing: &Sharing,
    ) -> Result<RentedJob, MarketError> {
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        let (all, live) = next.count_jobs_of(buyer);
        if live >= Keep::LivePerBuyer.most() {
            return Err(MarketError::Busy("20 jobs are waiting or running already"));
        }
        if all >= Keep::AllPerBuyer.most() {
            return Err(MarketError::Busy(
                "too many jobs in a short time; try again in a minute",
            ));
        }
        let paid = if free {
            None
        } else {
            Some(next.draw(buyer, ask.worst_vcpu_hours(), sharing)?)
        };
        let node = paid.as_ref().map_or(buyer, |draw| draw.seller().as_str());
        let record = Record::new(id, buyer.into(), node.into(), ask, now_secs());
        let job = RentedJob { record, paid };
        next.rented.insert(job.record.id().clone(), job.clone());
        self.commit(&mut state, next).await?;
        Ok(job)
    }

    /// Forget a job the Swarm never took, with all of its hours given back.
    ///
    /// # Errors
    /// The ledger cannot be written.
    pub async fn drop_job(&self, id: &str) -> Result<(), MarketError> {
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        if let Some(draw) = next.rented.remove(id).and_then(|job| job.paid) {
            next.return_draw(&draw);
        }
        self.commit(&mut state, next).await
    }

    /// Every job of `buyer`'s, newest first.
    pub async fn jobs_of(&self, buyer: &str) -> Vec<RentedJob> {
        let mut jobs: Vec<RentedJob> = {
            let state = self.state.lock().await;
            let own = |job: &&RentedJob| *job.record.owner() == buyer;
            state.rented.values().filter(own).cloned().collect()
        };
        jobs.sort_by_key(|job| std::cmp::Reverse(job.record.created_at()));
        jobs
    }

    /// Every job that has not ended.
    pub async fn live_jobs(&self) -> Vec<RentedJob> {
        let state = self.state.lock().await;
        let live = |job: &&RentedJob| job.record.outcome().is_none();
        state.rented.values().filter(live).cloned().collect()
    }

    /// Keep what was seen of a job, and settle its hours if it has ended.
    ///
    /// # Errors
    /// The ledger cannot be written.
    pub async fn keep_job(&self, job: RentedJob) -> Result<(), MarketError> {
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        next.settle_job(job);
        if next == state.state {
            return Ok(());
        }
        self.commit(&mut state, next).await
    }

    /// Drop the records of old jobs; their ids.
    ///
    /// # Errors
    /// The ledger cannot be written.
    pub async fn forget_old_jobs(&self, now: u64) -> Result<Vec<String>, MarketError> {
        let mut state = self.state.lock().await;
        let gone = state.old_jobs(now);
        if !gone.is_empty() {
            let mut next = state.clone();
            next.rented.retain(|id, _| !gone.contains(id));
            self.commit(&mut state, next).await?;
        }
        Ok(gone)
    }
}
