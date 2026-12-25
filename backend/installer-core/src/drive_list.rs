//! Asking `lsblk` for the machine's drives. Its answer is read, and the
//! drives chosen, by losos-project/common's `losos-install-core`.

use alloc::format;
use alloc::string::String;
use core::fmt::Display;

/// The one `lsblk` call of an install.
pub struct DriveList;

impl DriveList {
    /// Its arguments: JSON, sizes in bytes, the columns the choice needs.
    #[must_use]
    pub fn args() -> [&'static str; 4] {
        [
            "--json",
            "--bytes",
            "-o",
            "NAME,SIZE,RM,TYPE,MOUNTPOINTS,PKNAME",
        ]
    }

    /// The words for a call that failed.
    #[must_use]
    pub fn failed(status: impl Display, stderr: &str) -> String {
        format!("lsblk failed ({status}): {stderr}")
    }

    /// The words for an answer that does not parse, with how it starts.
    #[must_use]
    pub fn unreadable(answer: &str) -> String {
        format!(
            "could not parse lsblk output: {}",
            answer.chars().take(200).collect::<String>()
        )
    }
}

#[cfg(test)]
mod tests;
