//! The firmware's TPM event log, as Linux exposes it in
//! `/sys/kernel/security/tpm0/binary_bios_measurements`.
//!
//! A quote says what PCR 4 holds, not how it got there. The log says how:
//! one entry per extend, each with the digest that went in. Replaying the
//! log's SHA-256 digests for PCR 4 and arriving at the quoted value proves
//! the log is the true history of that PCR, and then its entries can be
//! judged one by one: every program the firmware started is there as an
//! `EV_EFI_BOOT_SERVICES_APPLICATION` with its Authenticode hash. That is
//! how a box tells the published unified kernel image, started straight by
//! the firmware, from a loader of someone's own that measures the expected
//! values into PCR 11 and then boots something else.
//!
//! The format is the TCG PC Client "crypto agile" log (TCG PC Client
//! Platform Firmware Profile, 10.2): little-endian, unlike the TPM's own
//! structures.

pub use losos_access_core::gateway::eventlog::{Event, LogError};
use losos_access_core::gateway::eventlog::{EventKind, EventLog};

pub const EV_NO_ACTION: u32 = EventKind::NoAction.code();
pub const EV_SEPARATOR: u32 = EventKind::Separator.code();
pub const EV_EFI_BOOT_SERVICES_APPLICATION: u32 = EventKind::BootServicesApplication.code();
pub const EV_EFI_ACTION: u32 = EventKind::EfiAction.code();

/// Every event in the log with its SHA-256 digest ([`EventLog::parse`]).
///
/// # Errors
/// Why the event log does not read.
pub fn parse(bytes: &[u8]) -> Result<Vec<Event>, LogError> {
    EventLog::parse(bytes)
}

/// The value `pcr` holds after `events`, from zero.
#[must_use]
pub fn replay(events: &[Event], pcr: u32) -> [u8; 32] {
    EventLog::new(events).replay(pcr)
}

/// The Authenticode hashes of every program the firmware started, in order.
///
/// # Errors
/// The kind of the first PCR 4 entry this box does not judge.
pub fn boot_applications(events: &[Event]) -> Result<Vec<[u8; 32]>, u32> {
    EventLog::new(events).boot_applications()
}
