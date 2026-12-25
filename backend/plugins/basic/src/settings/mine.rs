//! The rebuild this person started, kept in a cookie.

use alloc::format;
use alloc::string::{String, ToString};

/// The rebuild this browser started: its job and when, kept in a cookie so
/// the page that comes back after Apply knows which outcome is its own.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Mine {
    job: String,
    since: u64,
}

impl Mine {
    #[must_use]
    pub fn parse(cookie: &str) -> Option<Mine> {
        let (job, since) = cookie.split_once('.')?;
        let ok = !job.is_empty()
            && job.len() <= 64
            && job
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        let since = since.parse().ok()?;
        ok.then(|| Mine {
            job: job.to_string(),
            since,
        })
    }

    #[must_use]
    pub fn cookie(&self) -> String {
        format!(
            "losos_basic_job={}.{}; Path=/basic; Max-Age=86400; Secure; HttpOnly; SameSite=Lax",
            self.job, self.since
        )
    }

    #[must_use]
    pub fn gone() -> String {
        "losos_basic_job=; Path=/basic; Max-Age=0; Secure; HttpOnly; SameSite=Lax".to_string()
    }
}
