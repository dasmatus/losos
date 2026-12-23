//! Rented compute (`POST /market/compute/rent`): what a request may ask
//! for. Submitting it is in `rent_submit.rs`.

use serde::Deserialize;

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
}

impl RentableComputeConfig {
    /// The allow-listed images, from the file the edge's options write;
    /// unconfigured without it.
    pub(super) async fn load() -> Result<Self, ApiError> {
        let bytes = tokio::fs::read("/etc/losos/rentable-images.json")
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
}

#[cfg(test)]
mod tests {
    use super::{ComputeRentReq, RentableComputeConfig};

    fn request(image: &str, max_seconds: u32) -> ComputeRentReq {
        serde_json::from_value(serde_json::json!({
            "appliance_id": "buyer", "token": "t", "vcpu": 2, "memoryMib": 512,
            "image": image, "maxSeconds": max_seconds
        }))
        .expect("a request")
    }

    #[test]
    fn only_an_allow_listed_image_within_bounds_is_admitted() {
        let cfg = RentableComputeConfig {
            images: vec!["img".to_string()],
        };
        assert!(request("img", 5400).admit(&cfg).is_ok());
        assert!(request("other", 5400).admit(&cfg).is_err());
        assert!(request("img", 90_000).admit(&cfg).is_err());
        let none = RentableComputeConfig { images: vec![] };
        assert!(request("img", 5400).admit(&none).is_err());
    }
}
