//! The pictures a converted document brings with it.

use super::paths::PartPath;
use super::{ImportError, ImportLimits};
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use base64::Engine;

/// Decodes the pictures the browser sends.
pub(super) struct SentMedia;

impl SentMedia {
    /// Decode and validate the media map the browser sends with a converted
    /// body.
    pub(super) fn decode(
        media: &BTreeMap<String, String>,
    ) -> Result<Vec<(String, Vec<u8>)>, ImportError> {
        let mut out = Vec::with_capacity(media.len());
        let mut total: u64 = 0;
        for (name, encoded) in media {
            if !PartPath::safe_basename(name) {
                return Err(ImportError::InvalidMediaName(name.clone()));
            }
            // An encoded string this long cannot decode within the per-file cap.
            if encoded.len() as u64 > ImportLimits::media() / 3 * 4 + 4 {
                return Err(ImportError::MediaTooLarge(name.clone()));
            }
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(encoded.as_bytes())
                .map_err(|_| ImportError::InvalidMedia(name.clone()))?;
            let len = bytes.len() as u64;
            if len > ImportLimits::media() {
                return Err(ImportError::MediaTooLarge(name.clone()));
            }
            total = total.saturating_add(len);
            if total > ImportLimits::media_total() {
                return Err(ImportError::MediaTotalTooLarge);
            }
            out.push((name.clone(), bytes));
        }
        Ok(out)
    }
}
