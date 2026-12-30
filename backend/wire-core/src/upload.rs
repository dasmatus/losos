//! What the edge says about a disk image it was sent.

use alloc::string::ToString;

use losos_market_core::Refused;
use serde_json::Value;

/// Reads the edge's answer.
#[derive(Debug, Clone, Copy)]
pub struct Upload;

impl Upload {
    /// The stored image's own words from the edge, or its refusal.
    ///
    /// # Errors
    /// [`Refused`], with the edge's sentence where the owner can act on it.
    pub fn stored(status: u16, body: &str) -> Result<Value, Refused> {
        let not_taken = || Refused::new(502, "the edge did not take the image".to_string());
        let status = match status {
            200..=299 => return serde_json::from_str(body).map_err(|_| not_taken()),
            408 | 409 | 413 | 415 => status,
            400 | 404 => 400,
            other => {
                tracing::error!(status = other, "the edge refused an image upload");
                return Err(not_taken());
            }
        };
        Err(Refused::new(status, Refused::public_message(body)))
    }
}
