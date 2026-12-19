//! Rented compute (`POST /market/compute/rent`): what a request may ask
//! for, and the fenced Docker Swarm workload it becomes.

use serde::Deserialize;
use serde_json::Value;

use super::MarketAuth;
use crate::error::ApiError;
use crate::market::MarketError;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ComputeRentReq {
    #[serde(flatten)]
    pub(super) auth: MarketAuth,
    pub(super) vcpu: u32,
    pub(super) memory_mib: u32,
    pub(super) image: String,
    pub(super) max_seconds: u32,
    #[serde(default)]
    pub(super) command: Option<Vec<String>>,
    #[serde(default)]
    pub(super) network: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(super) struct RentableComputeConfig {
    #[serde(default)]
    pub(super) images: Vec<String>,
    #[serde(default, rename = "computePricePerCpuHour")]
    pub(super) compute_price_per_cpu_hour: u64,
    #[serde(default, rename = "computePricePerMibHour")]
    pub(super) compute_price_per_mib_hour: u64,
}

impl RentableComputeConfig {
    /// The allow-listed images and the prices, from the file the edge's
    /// options write; unconfigured without it.
    pub(super) async fn load() -> Result<Self, ApiError> {
        let bytes = tokio::fs::read("/etc/losos/skypilot-rentable-images.json")
            .await
            .map_err(|_| ApiError::Market(MarketError::Unconfigured))?;
        serde_json::from_slice(&bytes).map_err(|_| ApiError::Market(MarketError::Unconfigured))
    }
}

impl ComputeRentReq {
    /// Refused unless the image is allow-listed and the size, runtime and
    /// command are in bounds.
    pub(super) fn admit(&self, cfg: &RentableComputeConfig) -> Result<(), ApiError> {
        if cfg.images.is_empty() {
            return Err(ApiError::Market(MarketError::Unconfigured));
        }
        if !cfg.images.iter().any(|i| i == &self.image) {
            return Err(ApiError::Market(MarketError::Invalid(
                "image is not on the allow-list",
            )));
        }
        if self.vcpu == 0 || self.vcpu > 64 {
            return Err(ApiError::Market(MarketError::Invalid("vcpu must be 1..64")));
        }
        if self.memory_mib == 0 || self.memory_mib > 512 * 1024 {
            return Err(ApiError::Market(MarketError::Invalid(
                "memory_mib must be 1..524288",
            )));
        }
        if self.max_seconds == 0 || self.max_seconds > 24 * 3600 {
            return Err(ApiError::Market(MarketError::Invalid(
                "max_seconds must be 1..86400",
            )));
        }
        if self.command.as_ref().is_some_and(|c| c.len() > 64) {
            return Err(ApiError::Market(MarketError::Invalid(
                "command has at most 64 arguments",
            )));
        }
        Ok(())
    }

    /// The Job for this rental: non-root, no host mounts or devices, its
    /// runtime capped, labelled with the tenant and the prices.
    pub(super) fn job(&self, job_name: &str, cpu_price: u64, mib_price: u64) -> Value {
        let cpu_m = format!("{}m", self.vcpu.saturating_mul(1000));
        let mem_mi = format!("{}Mi", self.memory_mib);
        let owner_free = self.network.is_none();
        let mut container = serde_json::json!({
            "name": "job",
            "image": self.image,
            "resources": {
                "requests": { "cpu": cpu_m, "memory": mem_mi },
                "limits": { "cpu": format!("{}m", self.vcpu.saturating_mul(1000)), "memory": mem_mi }
            },
            "securityContext": {
                "runAsNonRoot": true,
                "allowPrivilegeEscalation": false,
                "capabilities": { "drop": ["ALL"] },
                "seccompProfile": { "type": "RuntimeDefault" }
            }
        });
        if let Some(command) = &self.command {
            if !command.is_empty() {
                container["command"] = serde_json::json!(command);
            }
        }
        serde_json::json!({
            "apiVersion": "batch/v1",
            "kind": "Job",
            "metadata": {
                "name": job_name,
                "namespace": "skypilot-jobs",
                "labels": {
                    "losos.dev/rent": "true",
                    "losos.dev/tenant": self.auth.appliance_id,
                    "losos.dev/kind": "compute"
                },
                "annotations": {
                    "losos.dev/max-seconds": self.max_seconds.to_string(),
                    "losos.dev/vcpu": self.vcpu.to_string(),
                    "losos.dev/memory-mib": self.memory_mib.to_string(),
                    "losos.dev/network-family": self.network.clone().unwrap_or_else(|| "owner".to_string()),
                    "losos.dev/owner-free": owner_free.to_string(),
                    "losos.dev/price-cpu-hour": cpu_price.to_string(),
                    "losos.dev/price-mib-hour": mib_price.to_string()
                }
            },
            "spec": {
                "backoffLimit": 0,
                "activeDeadlineSeconds": self.max_seconds,
                "ttlSecondsAfterFinished": 3600,
                "template": {
                    "metadata": { "labels": { "losos.dev/rent": "true", "losos.dev/tenant": self.auth.appliance_id } },
                    "spec": {
                        "restartPolicy": "Never",
                        "automountServiceAccountToken": false,
                        "securityContext": { "runAsNonRoot": true, "seccompProfile": { "type": "RuntimeDefault" } },
                        "containers": [container]
                    }
                }
            }
        })
    }
}
