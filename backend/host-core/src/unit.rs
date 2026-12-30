//! systemd-run's arguments for the jobs that outlive a request.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use losos_apps_core::apps::Action;
use losos_state_core::backup::{Job, Kind};

/// A backup or a restore.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(build)]
pub struct BackupUnit<'a> {
    kind: Kind,
    job: &'a str,
    /// The sealed credential the bucket's keys are in.
    credential: &'a str,
    log: &'a str,
    dir: &'a str,
    /// The file with the repository's password.
    password: &'a str,
    script: &'a str,
}

impl BackupUnit<'_> {
    /// The arguments.
    #[must_use]
    pub fn args(&self) -> Vec<String> {
        let log = self.log;
        [
            format!("--unit={}", Job::unit(self.kind, self.job)),
            format!("--description=losos {} {}", self.kind.as_str(), self.job),
            format!("--property=LoadCredentialEncrypted={}", self.credential),
            format!("--property=StandardOutput=append:{log}"),
            format!("--property=StandardError=append:{log}"),
            format!("--setenv=LOSOS_BACKUP_DIR={}", self.dir),
            format!("--setenv=RESTIC_PASSWORD_FILE={}", self.password),
            self.script.to_string(),
        ]
        .to_vec()
    }
}

/// One app's job.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(build)]
pub struct AppUnit<'a> {
    release: &'a str,
    action: Action,
    log: &'a str,
    dir: &'a str,
    script: &'a str,
}

impl AppUnit<'_> {
    /// The arguments.
    // The job reads everything else from the app's record, so nothing the
    // owner typed is an argument. `CollectMode` lets the next job for the
    // same app reuse the unit name after a failed one.
    #[must_use]
    pub fn args(&self) -> Vec<String> {
        let (log, release, action) = (self.log, self.release, self.action.as_str());
        [
            format!("--unit={}", Action::unit(release)),
            format!("--description=losos app {action} {release}"),
            "--property=CollectMode=inactive-or-failed".to_string(),
            format!("--property=StandardOutput=append:{log}"),
            format!("--property=StandardError=append:{log}"),
            format!("--setenv=LOSOS_APPS_DIR={}", self.dir),
            self.script.to_string(),
            action.to_string(),
            release.to_string(),
        ]
        .to_vec()
    }
}
