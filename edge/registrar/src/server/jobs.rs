//! Rented compute (`/market/compute/*`): run-once jobs on the mesh's Swarm.
//! A job that is not `paid` is the owner's own: it runs free, on their own
//! box, while that box shares compute. A paid one draws its longest run from
//! a paid compute order first and runs on that seller's box.

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use losos_jobs::{Ask, Rules};
use serde::Deserialize;

use super::{market_tenant, sharing_of, AppState, MarketAuth};
use crate::engine::Socket;
use crate::error::ApiError;
use crate::market::{Kind, Market, MarketError, RentedJob, Sharing};

mod runner;
mod shelf;
mod view;
mod watch;

use runner::Runner;
use shelf::Shelf;
use view::{JobView, JobsView};

/// `POST /market/compute/rent`.
#[derive(Debug, Deserialize)]
struct RentReq {
    #[serde(flatten)]
    auth: MarketAuth,
    #[serde(flatten)]
    ask: Ask,
    /// Runs on a seller's box, paid from the caller's compute orders;
    /// otherwise it runs free on the caller's own box.
    #[serde(default)]
    paid: bool,
}

/// The routes that name one job.
#[derive(Debug, Deserialize)]
struct JobReq {
    #[serde(flatten)]
    auth: MarketAuth,
    job: String,
}

/// What the edge runs jobs with: the Swarm, the rules and the kept logs.
pub(super) struct Jobs {
    runner: Runner<Socket>,
    rules: Rules,
    shelf: Shelf,
}

impl Jobs {
    pub(super) fn routes() -> Router<AppState> {
        Router::new()
            .route("/market/compute/rent", post(Self::rent))
            .route("/market/compute/jobs", post(Self::list))
            .route("/market/compute/jobs/logs", post(Self::logs))
            .route("/market/compute/jobs/stop", post(Self::stop))
    }

    /// The jobs side of this edge, when its operator set it up.
    pub(super) async fn of(st: &AppState) -> Result<Self, MarketError> {
        let off = MarketError::Unconfigured;
        let (Some(socket), Some(file)) = (&st.opts.engine_socket, &st.opts.jobs_file) else {
            return Err(off);
        };
        let state_file = st.opts.market.as_ref().map(|market| &market.state_file);
        let bytes = tokio::fs::read(file).await?;
        Ok(Self {
            runner: Runner::on(Socket::at(socket).map_err(|why| Runner::<Socket>::down(&why))?),
            rules: serde_json::from_slice(&bytes)?,
            shelf: Shelf::beside(state_file.ok_or(off)?),
        })
    }

    async fn rent(
        State(st): State<AppState>,
        Json(req): Json<RentReq>,
    ) -> Result<(StatusCode, Json<JobView>), ApiError> {
        let market = market_tenant(&st, &req.auth).await?;
        let sharing = sharing_of(&st).await?;
        let jobs = Self::of(&st).await.map_err(ApiError::Market)?;
        let job = jobs
            .start(&market, &sharing, req)
            .await
            .map_err(ApiError::Market)?;
        Ok((StatusCode::ACCEPTED, Json(JobView::of(&job, None))))
    }

    /// Admit a job, pay for it and hand it to the Swarm. A job the Swarm
    /// refuses gives its hours back.
    async fn start(
        &self,
        market: &Market,
        sharing: &Sharing,
        req: RentReq,
    ) -> Result<RentedJob, MarketError> {
        req.ask
            .check(&self.rules)
            .map_err(|why| MarketError::Invalid(why.said()))?;
        let buyer = req.auth.appliance_id.as_str();
        let free = !req.paid;
        if free && !sharing.allows(buyer, Kind::Compute) {
            return Err(MarketError::Invalid(
                "a job that is not paid for runs only on your own box, which shares no compute",
            ));
        }
        let id = crate::identity::random_hex(8)
            .map(|hex| format!("rent-{hex}"))
            .ok_or(MarketError::Unavailable("this edge has no random numbers"))?;
        let job = market.take_job(buyer, id, req.ask, free, sharing).await?;
        if let Err(why) = self.runner.start(&job).await {
            market.drop_job(&job.record.id).await?;
            return Err(why);
        }
        Ok(job)
    }

    async fn list(
        State(st): State<AppState>,
        Json(auth): Json<MarketAuth>,
    ) -> Result<Json<JobsView>, ApiError> {
        let market = market_tenant(&st, &auth).await?;
        let rules = Self::of(&st).await.map_err(ApiError::Market)?.rules;
        let jobs = market.jobs_of(&auth.appliance_id).await;
        let jobs = jobs.iter().map(|job| JobView::of(job, None)).collect();
        Ok(Json(JobsView { rules, jobs }))
    }

    /// One of the caller's jobs; another tenant's reads as not there.
    async fn mine(market: &Market, req: &JobReq) -> Result<RentedJob, ApiError> {
        market
            .jobs_of(&req.auth.appliance_id)
            .await
            .into_iter()
            .find(|job| job.record.id == req.job)
            .ok_or(ApiError::Market(MarketError::NotFound))
    }

    /// What a job wrote: read from the Swarm while it lives, and from the
    /// kept copy after.
    async fn logs(
        State(st): State<AppState>,
        Json(req): Json<JobReq>,
    ) -> Result<Json<JobView>, ApiError> {
        let market = market_tenant(&st, &req.auth).await?;
        let job = Self::mine(&market, &req).await?;
        let jobs = Self::of(&st).await.map_err(ApiError::Market)?;
        let text = if job.record.outcome.is_some() {
            jobs.shelf.read(&job.record.id).await
        } else {
            jobs.runner
                .logs(&job.record.id)
                .await
                .map_err(ApiError::Market)?
                .text
        };
        Ok(Json(JobView::of(&job, Some(text))))
    }

    async fn stop(
        State(st): State<AppState>,
        Json(req): Json<JobReq>,
    ) -> Result<Json<JobView>, ApiError> {
        let market = market_tenant(&st, &req.auth).await?;
        let mut job = Self::mine(&market, &req).await?;
        let jobs = Self::of(&st).await.map_err(ApiError::Market)?;
        if job.record.stop(crate::market::now_secs()) {
            jobs.finish(&market, &job).await.map_err(ApiError::Market)?;
        }
        Ok(Json(JobView::of(&job, None)))
    }
}
