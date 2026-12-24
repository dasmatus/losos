//! Problem reports as GitHub issues, for the box and for the installer.
//!
//! The box notices a service that failed, a program that crashed and one the
//! kernel killed for memory (the `problems` plugin); the installer notices an
//! install that stopped and memory or processor use that spiked while it ran
//! (`backend/src/install_report.rs`). Both write the report here, show the
//! whole text to the person first, and send it only once that person signs
//! in to GitHub and approves it.
//!
//! What every report shares with LosOS Desktop's is `losos-report-core`
//! from losos-project/common, re-exported here: the System table, the
//! [`Report::with_note`] quote, fingerprints, redaction, and GitHub's device
//! flow ([`Target::send`]) behind a [`Transport`] that the plugin fills with
//! the host's `http` import and the installer with curl. The token that
//! comes back lives in memory for that one report. It belongs to a GitHub
//! App whose only permission is issues.
//!
//! This crate adds what only LosOS reports: the box's problems
//! ([`problem`]), the installer's spikes ([`install`]), and the problems the
//! handbook already explains ([`known`]), which name the page instead.
#![no_std]

extern crate alloc;

pub mod install;
pub mod known;
pub mod problem;

pub use known::Known;
pub use losos_report_core::{
    Call, Failure, FormFields, Limit, LogLines, Meminfo, OsRelease, Progress, Refusal, Report,
    ReportText, Section, Source, System, SystemFiles, Target, Transport,
};
