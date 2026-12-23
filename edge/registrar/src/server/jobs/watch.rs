//! The pass over live jobs: ends the ones that are done, over their time or
//! gone, keeps what they wrote, and clears the Swarm of what is left over.

use losos_jobs::{Next, Seen};

use super::super::AppState;
use super::Jobs;
use crate::market::{now_secs, Market, MarketError, RentedJob};

/// How long a new job's service may take to appear.
enum Grace {
    Appear,
}

impl Grace {
    fn seconds(&self) -> u64 {
        match self {
            Self::Appear => 60,
        }
    }
}

impl Jobs {
    /// One pass, on an edge that runs jobs. A failure is logged and the next
    /// pass tries again.
    pub(in crate::server) async fn tend(st: &AppState, market: &Market) {
        let Ok(jobs) = Self::of(st).await else {
            return;
        };
        if let Err(why) = jobs.pass(market).await {
            tracing::warn!(target: "losos_registrar::market", "jobs pass: {why}");
        }
    }

    async fn pass(&self, market: &Market) -> Result<(), MarketError> {
        // The services first: a job is in the ledger before it has one, so a
        // service with no live job is always left over.
        let names = self.runner.names().await?;
        let live = market.live_jobs().await;
        for name in &names {
            if !live.iter().any(|job| job.record.id == *name) {
                self.runner.remove(name).await?;
            }
        }
        let now = now_secs();
        for mut job in live {
            let id = &job.record.id;
            let seen = if names.contains(id) {
                self.runner.look(id).await?
            } else if now < job.record.created_at + Grace::Appear.seconds() {
                continue;
            } else {
                Seen::lost()
            };
            match job.record.look(&seen, now) {
                Next::Wait => market.keep_job(job).await?,
                Next::End(_) => self.finish(market, &job).await?,
            }
        }
        for id in market.forget_old_jobs(now).await? {
            self.shelf.drop(&id).await?;
        }
        Ok(())
    }

    /// Keep what an ended job wrote, settle its hours, then remove it. Lost
    /// output does not hold up the money.
    pub(super) async fn finish(&self, market: &Market, job: &RentedJob) -> Result<(), MarketError> {
        let id = &job.record.id;
        if let Ok(logs) = self.runner.logs(id).await {
            self.shelf.keep(id, &logs.text).await?;
        }
        market.keep_job(job.clone()).await?;
        self.runner.remove(id).await
    }
}
