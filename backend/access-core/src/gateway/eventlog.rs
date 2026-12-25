//! The firmware's TPM event log, as Linux exposes it in
//! `/sys/kernel/security/tpm0/binary_bios_measurements`: the TCG PC Client
//! "crypto agile" log, little-endian. Replaying it to the quoted PCR proves
//! it is that PCR's true history, whose entries can then be judged one by one.

use alloc::vec::Vec;

mod reader;

use super::tpm::{Algorithm, Pcr};
use reader::Reader;

/// The kinds of event a box reads in PCR 4.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum EventKind {
    NoAction = 0x0000_0003,
    Separator = 0x0000_0004,
    /// A program the firmware started, with its Authenticode hash.
    BootServicesApplication = 0x8000_0003,
    EfiAction = 0x8000_0007,
}

impl EventKind {
    #[must_use]
    pub const fn code(self) -> u32 {
        self as u32
    }

    fn from_code(code: u32) -> Option<EventKind> {
        [
            Self::NoAction,
            Self::Separator,
            Self::BootServicesApplication,
            Self::EfiAction,
        ]
        .into_iter()
        .find(|kind| kind.code() == code)
    }
}

/// Why the log does not read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LogError {
    #[error("the event log is not a crypto-agile TCG log: {0}")]
    Malformed(&'static str),
}

/// One extend: which PCR, what kind of event, the SHA-256 digest that went
/// in, and the event's own data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pcr: u32,
    kind: u32,
    sha256: [u8; 32],
    data: Vec<u8>,
}

impl Event {
    /// The next entry of the log, whose banks have the digest sizes `banks`.
    /// `None` where some firmware pads the log with zeroes.
    fn read(reader: &mut Reader<'_>, banks: &[(u16, usize)]) -> Result<Option<Event>, LogError> {
        let pcr = reader.u32()?;
        let kind = reader.u32()?;
        let count = reader.u32()?;
        if count == 0 && pcr == 0 && kind == 0 {
            return Ok(None);
        }
        let mut sha256 = None;
        for _ in 0..count {
            let alg = reader.u16()?;
            let size = banks
                .iter()
                .find(|(bank, _)| *bank == alg)
                .map(|(_, size)| *size)
                .ok_or(LogError::Malformed(
                    "a digest of a bank the header did not name",
                ))?;
            let digest = reader.take(size)?;
            if alg == Algorithm::Sha256.id() {
                sha256 = Some(
                    <[u8; 32]>::try_from(digest)
                        .map_err(|_| LogError::Malformed("a SHA-256 digest of the wrong size"))?,
                );
            }
        }
        let size = reader.u32()? as usize;
        let data = reader.take(size)?.to_vec();
        Ok(Some(Event {
            pcr,
            kind,
            sha256: sha256.ok_or(LogError::Malformed("an entry without a SHA-256 digest"))?,
            data,
        }))
    }
}

/// The firmware's log, or as much of one as is kept.
#[derive(losos_fields::Fields)]
#[fields(names(value), new)]
pub struct EventLog<'a>(&'a [Event]);

impl EventLog<'_> {
    /// Every event in the log with its SHA-256 digest. An entry without one
    /// is an error, since the SHA-256 bank is the one quoted.
    ///
    /// # Errors
    /// Why the event log does not read.
    pub fn parse(bytes: &[u8]) -> Result<Vec<Event>, LogError> {
        let mut reader = Reader::new(bytes);
        let banks = Self::read_header(&mut reader)?;
        let mut events = Vec::new();
        while reader.rest() > 0 {
            // More entries than any real boot makes; a bound, not a guess.
            if events.len() >= 10_000 {
                return Err(LogError::Malformed("too many entries"));
            }
            match Event::read(&mut reader, &banks)? {
                Some(event) => events.push(event),
                None => break,
            }
        }
        Ok(events)
    }

    /// The header, a `TCG_PCR_EVENT` with a SHA-1 sized digest field: the
    /// digest size of each bank it names.
    fn read_header(reader: &mut Reader<'_>) -> Result<Vec<(u16, usize)>, LogError> {
        let _pcr = reader.u32()?;
        if reader.u32()? != EventKind::NoAction.code() {
            return Err(LogError::Malformed("the first entry is not the header"));
        }
        reader.take(20)?;
        let size = reader.u32()? as usize;
        let mut header = Reader::new(reader.take(size)?);
        if header.take(16)? != Self::spec_id() {
            return Err(LogError::Malformed("no Spec ID Event03 header"));
        }
        header.take(4 + 4)?; // platform class, version, errata, uintn size
        let count = header.u32()?;
        if count == 0 || count > 8 {
            return Err(LogError::Malformed("an implausible number of banks"));
        }
        let mut banks = Vec::new();
        for _ in 0..count {
            banks.push((header.u16()?, usize::from(header.u16()?)));
        }
        let vendor = header.u8()?;
        header.take(usize::from(vendor))?;
        Ok(banks)
    }

    const fn spec_id() -> &'static [u8; 16] {
        b"Spec ID Event03\0"
    }

    /// The value `pcr` holds after the events, from zero. `EV_NO_ACTION`
    /// entries are not extended.
    #[must_use]
    pub fn replay(&self, pcr: u32) -> [u8; 32] {
        self.0
            .iter()
            .filter(|event| event.pcr == pcr && event.kind != EventKind::NoAction.code())
            .fold(Pcr::default(), |acc, event| acc.extend(&event.sha256))
            .value()
    }

    /// The Authenticode hash of each program the firmware started, in order.
    ///
    /// # Errors
    /// The kind of the first PCR 4 entry that is neither a program, a
    /// separator nor a plain action.
    pub fn boot_applications(&self) -> Result<Vec<[u8; 32]>, u32> {
        let mut apps = Vec::new();
        for event in self.0.iter().filter(|event| event.pcr == 4) {
            match EventKind::from_code(event.kind) {
                Some(EventKind::BootServicesApplication) => apps.push(event.sha256),
                Some(_) => {}
                None => return Err(event.kind),
            }
        }
        Ok(apps)
    }
}

#[cfg(test)]
pub(crate) mod tests;
