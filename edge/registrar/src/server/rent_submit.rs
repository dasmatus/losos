//! Submitting a rented compute job. Nothing on the mesh runs one yet, so a
//! job that is otherwise in order is refused before it draws any vCPU-hours
//! from a paid compute order (`crate::market`'s `compute_use.rs`).

use serde_json::Value;

use super::rent::{ComputeRentReq, RentableComputeConfig};
use crate::error::ApiError;
use crate::market::{Kind, MarketError, Sharing};

impl ComputeRentReq {
    /// Admit the job, then refuse it: the mesh cannot run it yet. A job with
    /// no billing network is the owner's own, and is only ever for a caller
    /// whose box shares compute.
    pub(super) async fn submit(&self, sharing: &Sharing) -> Result<Value, ApiError> {
        let cfg = RentableComputeConfig::load().await?;
        self.admit(&cfg)?;
        if self.network.is_none() && !sharing.allows(&self.auth.appliance_id, Kind::Compute) {
            return Err(ApiError::Market(MarketError::Invalid(
                "a job without a network runs only on your own box, which shares no compute",
            )));
        }
        Err(ApiError::Market(MarketError::Unavailable(
            "compute cluster unavailable",
        )))
    }
}
