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
            if !live.iter().any(|job| *job.record().id() == *name) {
                self.runner.remove(name).await?;
            }
        }
        let now = now_secs();
        for job in live {
            let id = job.record().id().clone();
            if let Err(why) = self.look_at(market, job, names.contains(&id), now).await {
                tracing::warn!(target: "losos_registrar::market", "job {id}: {why}");
            }
        }
        for id in market.forget_old_jobs(now).await? {
            self.shelf.drop(&id).await?;
        }
        Ok(())
    }

    /// One look at one live job, whose service is `there` or not.
    async fn look_at(
        &self,
        market: &Market,
        mut job: RentedJob,
        there: bool,
        now: u64,
    ) -> Result<(), MarketError> {
        let seen = if there {
            self.runner.look(job.record().id()).await?
        } else if now < job.record().created_at() + Grace::Appear.seconds() {
            return Ok(());
        } else {
            Seen::lost()
        };
        let late = job.record().past_limit(now);
        if let Next::End(_) = job.record_mut().look(&seen, now) {
            return self.finish(market, &job).await;
        }
        let kept = market.keep_job(job.clone()).await;
        if kept.is_err() && late {
            self.runner.remove(job.record().id()).await?;
        }
        kept
    }

    /// End a job for its owner. One last look first: the ledger may not know
    /// yet that it ran, and a job that ran is not free.
    pub(super) async fn stop_now(
        &self,
        market: &Market,
        job: &mut RentedJob,
    ) -> Result<(), MarketError> {
        if job.record().outcome().is_some() {
            return Ok(());
        }
        let now = now_secs();
        let there = self.runner.names().await?.contains(job.record().id());
        let next = if there {
            let seen = self.runner.look(job.record().id()).await?;
            job.record_mut().look(&seen, now)
        } else {
            Next::Wait
        };
        if next == Next::Wait {
            job.record_mut().stop(now);
        }
        self.finish(market, job).await
    }

    /// Keep what an ended job wrote, settle its hours and remove it. A full
    /// disk loses the first two for now, and never keeps a job running.
    async fn finish(&self, market: &Market, job: &RentedJob) -> Result<(), MarketError> {
        let id = job.record().id();
        if let Ok(logs) = self.runner.logs(id).await {
            if let Err(why) = self.shelf.keep(id, logs.text()).await {
                tracing::warn!(target: "losos_registrar::market", "the output of {id} is lost: {why}");
            }
        }
        let kept = market.keep_job(job.clone()).await;
        self.runner.remove(id).await?;
        kept
    }
}
