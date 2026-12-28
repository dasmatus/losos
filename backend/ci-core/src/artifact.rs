//! Build outputs: what an artifact may be called and how large it may be.

mod room;

pub use room::Room;

use alloc::format;
use alloc::string::String;

/// The bounds an artifact keeps to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit {
    /// One artifact, gzipped, in bytes: what the edge carries.
    Bytes = 24 * 1024 * 1024,
    /// What one artifact may read in before it is gzipped.
    Raw = 256 * 1024 * 1024,
    /// Artifacts one job may keep.
    PerJob = 16,
    /// The longest name.
    NameLen = 100,
}

impl Limit {
    #[must_use]
    pub fn get(self) -> usize {
        self as usize
    }
}

/// One kept artifact.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, losos_fields::Fields)]
#[fields(get, build)]
pub struct Artifact {
    job: i64,
    name: String,
    size: u64,
}

impl Artifact {
    /// Whether `name` may name an artifact: letters, digits, `.`, `_`, `-`.
    #[must_use]
    pub fn valid_name(name: &str) -> bool {
        !name.is_empty()
            && name.len() <= Limit::NameLen.get()
            && !name.starts_with('.')
            && name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
    }

    /// The file `name` is kept in.
    #[must_use]
    pub fn file(name: &str) -> String {
        format!("{name}.tar.gz")
    }

    /// The artifact a file in a job's folder holds, if it holds one.
    #[must_use]
    pub fn of_file(file: &str) -> Option<&str> {
        file.strip_suffix(".tar.gz")
            .filter(|name| Self::valid_name(name))
    }

    /// Whether `job` may keep `size` bytes as `name`. `taken` is every name
    /// the run already holds: GitHub refuses a second upload under one name.
    /// # Errors
    /// When the name, the size or the job's count breaks a rule.
    pub fn admit(job: i64, name: &str, size: usize, taken: &[Artifact]) -> Result<(), String> {
        if !Self::valid_name(name) {
            return Err(format!(
                "{name:?} is not an artifact name: letters, digits, . _ and -"
            ));
        }
        if size > Limit::Bytes.get() {
            return Err(format!("{name} is over {} MiB", Limit::Bytes.get() >> 20));
        }
        if taken.iter().any(|kept| kept.name == name) {
            return Err(format!("the run already has an artifact named {name}"));
        }
        if taken.iter().filter(|kept| kept.job == job).count() >= Limit::PerJob.get() {
            return Err(format!(
                "a job keeps at most {} artifacts",
                Limit::PerJob.get()
            ));
        }
        Ok(())
    }
}

/// `if-no-files-found`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Missing {
    Warn,
    Error,
    Ignore,
}

impl Missing {
    #[must_use]
    pub fn parse(word: &str) -> Missing {
        match word {
            "error" => Missing::Error,
            "ignore" => Missing::Ignore,
            _ => Missing::Warn,
        }
    }
}

#[cfg(test)]
mod tests;
