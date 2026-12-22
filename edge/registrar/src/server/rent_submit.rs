//! Submitting a rented compute job. A job with no billing network is the
//! owner's own: it runs free, only on the caller's own node, and only while
//! that box shares compute. Every other job draws its worst case from one
//! of the caller's paid compute orders first, and runs on that seller's node.

use serde_json::Value;

use super::rent::{ComputeRentReq, Placement, RentableComputeConfig};
use super::{kube_access, kube_create, AppState};
use crate::error::ApiError;
use crate::market::{ComputeDraw, Kind, Market, MarketError, Sharing};

impl ComputeRentReq {
    /// Admit the job, pay for it and hand it to the mesh's apiserver. A job
    /// the apiserver refuses gives its vCPU-hours back to the order.
    pub(super) async fn submit(
        &self,
        st: &AppState,
        market: &Market,
        sharing: &Sharing,
    ) -> Result<Value, ApiError> {
        let cfg = RentableComputeConfig::load().await?;
        self.admit(&cfg)?;
        let kube = kube_access(st).await.map_err(|e| match e {
            ApiError::MeshUnconfigured | ApiError::KubeApi(_) => {
                ApiError::Market(MarketError::Unavailable("compute cluster unavailable"))
            }
            other => other,
        })?;
        let draw = self.draw(market, sharing).await?;
        let owner_free = draw.is_none();
        let place = Placement {
            node: draw
                .as_ref()
                .map_or(self.auth.appliance_id.as_str(), |paid| paid.seller.as_str()),
            order: draw.as_ref().map(|paid| paid.order_id.as_str()),
            cpu_price: if owner_free {
                0
            } else {
                cfg.compute_price_per_cpu_hour
            },
            mib_price: if owner_free {
                0
            } else {
                cfg.compute_price_per_mib_hour
            },
        };
        let id = crate::identity::random_hex(8)
            .unwrap_or_else(|| format!("{}", crate::market::now_secs()));
        let job_name = format!("rent-{id}");
        let job = self.job(&job_name, &place);
        let url = format!("{}/apis/batch/v1/namespaces/skypilot-jobs/jobs", kube.api);
        if let Err(e) = kube_create(&kube, &url, &job).await {
            if let Some(paid) = &draw {
                market.return_compute(paid).await?;
            }
            return Err(match e {
                ApiError::KubeApi(_) => {
                    ApiError::Market(MarketError::Unavailable("could not submit compute job"))
                }
                other => other,
            });
        }
        Ok(serde_json::json!({
            "job": job_name,
            "namespace": "skypilot-jobs",
            "state": "submitted",
            "maxSeconds": self.max_seconds,
            "order": place.order,
            "metering": {
                "unit": "compute-seconds",
                "ownerFree": owner_free,
                "vcpuHoursDrawn": draw.as_ref().map_or(0, |paid| paid.vcpu_hours),
                "pricePerCpuHour": place.cpu_price,
                "pricePerMibHour": place.mib_price
            }
        }))
    }

    /// `None` for the owner's own free job, after checking the caller's box
    /// shares compute; otherwise what this job took from a paid order.
    async fn draw(
        &self,
        market: &Market,
        sharing: &Sharing,
    ) -> Result<Option<ComputeDraw>, ApiError> {
        let caller = self.auth.appliance_id.as_str();
        if self.network.is_none() {
            return if sharing.allows(caller, Kind::Compute) {
                Ok(None)
            } else {
                Err(ApiError::Market(MarketError::Invalid(
                    "a job without a network runs only on your own box, which shares no compute",
                )))
            };
        }
        market
            .draw_compute(caller, self.vcpu_hours(), sharing)
            .await
            .map(Some)
            .map_err(ApiError::Market)
    }
}
