//! What a job is called and how long it may take when a runner gets it.

use alloc::format;
use alloc::string::{String, ToString};
use serde_json::Value;

/// A job on its way to a runner.
pub struct Handover;

impl Handover {
    /// `CI / test (1)`.
    #[must_use]
    pub fn title(workflow: &str, job: &str) -> String {
        format!("{workflow} / {job}")
    }

    /// The same for the edge, which takes 200 characters.
    #[must_use]
    pub fn edge_title(workflow: &str, job: &str) -> String {
        Self::title(workflow, job).chars().take(200).collect()
    }

    /// `timeout-minutes` as the edge takes it: a minute to six hours.
    #[must_use]
    pub fn edge_seconds(minutes: u32) -> u32 {
        minutes.saturating_mul(60).clamp(60, 6 * 3600)
    }

    /// The seconds a planned job's payload gives it, six hours when it does
    /// not say.
    #[must_use]
    pub fn seconds(payload: &Value) -> u32 {
        payload
            .get("timeoutMinutes")
            .and_then(Value::as_u64)
            .map_or(360, |minutes| u32::try_from(minutes).unwrap_or(u32::MAX))
            .saturating_mul(60)
    }

    /// The row a runner's report names, in the one spelling an id has.
    /// # Errors
    /// When `id` is not such a number.
    pub fn job_id(id: &str) -> Result<i64, String> {
        let refused = || "invalid job id".to_string();
        if id.is_empty() || !id.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(refused());
        }
        let number: i64 = id
            .parse()
            .map_err(|err: core::num::ParseIntError| err.to_string())?;
        if number <= 0 || number.to_string() != id {
            return Err(refused());
        }
        Ok(number)
    }
}
