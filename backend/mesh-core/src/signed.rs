//! A signature that checked out, and whether its time is one to believe.

use alloc::format;
use alloc::string::String;

/// A signature that checked out: who signed, with which key, and when.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, build)]
pub struct Signed {
    box_name: String,
    key: String,
    at: i64,
}

impl Signed {
    /// Refuse a signature over five minutes ahead of this box's clock (it
    /// would win every clash) or older than the last one taken (a rollback).
    ///
    /// # Errors
    /// With the sentence the owner reads.
    pub fn check_time(&self, now: i64, last: Option<i64>) -> Result<(), String> {
        if self.at > now + 300 {
            return Err(format!(
                "it is signed for {}, ahead of this box's clock ({now})",
                self.at
            ));
        }
        match last {
            Some(last) if self.at < last => Err(format!(
                "it is signed at {}, older than the configuration this box already has ({last})",
                self.at
            )),
            _ => Ok(()),
        }
    }
}
