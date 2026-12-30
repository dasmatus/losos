//! Admin-API abuse controls: a per-address throttle on failed authentication
//! and an append-only audit log of admin-plane mutations.
//!
//! Both are keyed on the *remote address* and both are wired in at one place,
//! `http::guarded`, so no route can be added that has one without the other.
//! How long a source waits and what a line says are `losos-admission-core`'s.

use std::io::Write;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use losos_admission_core::audit::Line;
use losos_admission_core::throttle::Attempts;

/// Where the audit log lives. A constant, deliberately not read from the
/// environment: `/var` is bind-mounted from `/persist`, so this survives the
/// nightly reboot, and no input can steer where the daemon appends.
pub const AUDIT_LOG: &str = "/var/lib/losos/audit.log";

/// [`Attempts`] by remote address, shared by the HTTP workers.
#[derive(Default)]
pub struct Throttle {
    sources: Mutex<Attempts<Instant>>,
}

impl Throttle {
    fn sources(&self) -> MutexGuard<'_, Attempts<Instant>> {
        self.sources.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// `Err(retry_after)` while `addr` is inside its penalty window.
    pub(crate) fn check(&self, addr: &str, now: Instant) -> Result<(), Duration> {
        self.sources().check(addr, now)
    }

    pub fn record_failure(&self, addr: &str, now: Instant) {
        self.sources().fail(addr, now);
    }

    /// A correct token clears the source's history: no permanent lockout.
    pub fn record_success(&self, addr: &str) {
        self.sources().succeed(addr);
    }
}

/// Append-only JSON-lines log at [`AUDIT_LOG`], a [`Line`] each.
///
/// Mode 0600, `O_APPEND`. A write failure is reported to the journal and
/// does not fail the request: a full disk must not stop the owner
/// administering the box. It is not tamper-evident.
// There is deliberately no way to point this at another path: the file name
// is the constant above and nothing else reaches the code that opens it.
pub struct Audit;

impl Audit {
    pub fn record(&self, route: &str, outcome: &str, remote: &str) {
        self.record_as(route, outcome, remote, None);
    }

    pub fn record_as(&self, route: &str, outcome: &str, remote: &str, who: Option<&str>) {
        let line = Line::build()
            .at(&chrono::Utc::now().to_rfc3339())
            .route(route)
            .outcome(outcome)
            .remote(remote)
            .who(who)
            .done()
            .text();
        if let Err(e) = Self::append(&line) {
            tracing::error!(error = ?e, path = AUDIT_LOG, "audit log write failed");
        }
    }

    fn append(line: &str) -> std::io::Result<()> {
        use std::os::unix::fs::OpenOptionsExt;
        std::fs::create_dir_all(Path::new(AUDIT_LOG).parent().unwrap_or(Path::new("/")))?;
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .mode(0o600)
            .open(AUDIT_LOG)?
            .write_all(line.as_bytes())
    }
}
