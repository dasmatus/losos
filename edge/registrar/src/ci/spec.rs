//! What a job may ask for.

use super::{JobSpec, MAX_PAYLOAD_BYTES, MAX_TIMEOUT_SECS};

impl JobSpec {
    /// Why this job is refused, or `None`.
    pub(crate) fn fault(&self) -> Option<&'static str> {
        let payload = serde_json::to_vec(&self.payload).map_or(usize::MAX, |v| v.len());
        if self.name.trim().is_empty() || self.name.len() > 200 || self.name.contains('\n') {
            Some("a job's name is one line of at most 200 characters")
        } else if !self.payload.is_object() || payload > MAX_PAYLOAD_BYTES {
            Some("a job is a JSON object of at most 256 KiB")
        } else if self.timeout_secs == 0 || self.timeout_secs > MAX_TIMEOUT_SECS {
            Some("the timeout is between 1 second and 6 hours")
        } else if self.repo.len() > 200
            || !(self.commit.is_empty()
                || (self.commit.len() == 40 && self.commit.chars().all(|c| c.is_ascii_hexdigit())))
        {
            Some("the commit is 40 hex characters")
        } else {
            None
        }
    }
}
