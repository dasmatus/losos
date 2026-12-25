//! The box's recovery code: one UUID, minted once and shown on demand. It is
//! the password of the box's backups, so it opens one on an erased or
//! reinstalled box, and a restore brings the old code back with the data.

// The copy that matters is the owner's, on paper or in a password manager:
// everything the box can write is inside the volume a reinstall wipes, so the
// file on the box is only there to show the code again. A code that changed
// between two reads would make the owner's copy worthless, so one is minted
// only when there is no usable file at all. The code is never logged and never
// an argument of a program.

use alloc::string::{String, ToString};
use core::fmt;
use serde::{Deserialize, Serialize};

mod code;
mod memory;

pub use code::Code;
pub use memory::MemoryStore;

/// Why a code is minted. The two cases deserve different volumes in the
/// journal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MintReason {
    /// No file at all, or an empty one whose write never landed: a fresh
    /// installation, once in the box's life.
    Absent,
    /// A file that is not a code. It is written atomically, so this is
    /// failing storage or tampering, and what the owner wrote down is lost.
    Malformed,
}

/// What to do about the code file as it was found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ensure {
    /// It holds a usable code: return it untouched. Every call after the
    /// first ends here.
    Keep(String),
    /// Nothing usable: generate a code and write it.
    Mint(MintReason),
}

impl Ensure {
    /// Decide from the file's contents, `None` when there is no file.
    /// Surrounding whitespace, the trailing newline above all, is not
    /// corruption.
    #[must_use]
    pub fn plan(existing: Option<&str>) -> Self {
        match existing.map(str::trim) {
            None | Some("") => Ensure::Mint(MintReason::Absent),
            Some(code) if Code::is_well_formed(code) => Ensure::Keep(code.to_string()),
            Some(_) => Ensure::Mint(MintReason::Malformed),
        }
    }
}

/// The effects [`Recovery::ensure`] needs: a file and random bytes.
pub trait CodeStore {
    /// The code file's contents, or `None` if it does not exist.
    ///
    /// # Errors
    /// When the file exists but cannot be read. Never `None` then: minting
    /// over it would destroy a good code.
    fn read_code(&mut self) -> anyhow::Result<Option<String>>;
    /// Write the code out at 0600, atomically.
    ///
    /// # Errors
    /// When the file cannot be written.
    fn write_code(&mut self, code: &str) -> anyhow::Result<()>;
    /// 16 bytes of cryptographic randomness.
    ///
    /// # Errors
    /// When the system random source fails.
    fn fresh_bytes(&mut self) -> anyhow::Result<[u8; 16]>;
}

/// The code, and whether this call created it, so the wizard can say "write
/// this down now" once and "here it is again" afterwards.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, take(code))]
pub struct Recovery {
    /// The code itself.
    code: String,
    /// Whether this call minted it. Not persisted.
    minted: bool,
}

impl fmt::Debug for Recovery {
    /// Redacted: `tracing` takes `?value`, and a derived `Debug` would put
    /// the code in the journal.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Recovery")
            .field("code", &"<redacted>")
            .field("minted", &self.minted)
            .finish()
    }
}

impl Recovery {
    /// Read the code, minting one only if there is none to read.
    ///
    /// # Errors
    /// When the code cannot be read or a new one written.
    pub fn ensure<S: CodeStore + ?Sized>(store: &mut S) -> anyhow::Result<Self> {
        let reason = match Ensure::plan(store.read_code()?.as_deref()) {
            Ensure::Keep(code) => {
                return Ok(Recovery {
                    code,
                    minted: false,
                })
            }
            Ensure::Mint(reason) => reason,
        };
        if reason == MintReason::Malformed {
            tracing::error!(
                "the recovery code file does not contain a UUID; minting a new code — \
                 any code the owner wrote down before now is no longer the one this \
                 appliance will present"
            );
        }
        let code = Code::from_bytes(store.fresh_bytes()?);
        store.write_code(&code)?;
        tracing::info!(?reason, "minted the appliance recovery code");
        Ok(Recovery { code, minted: true })
    }
}

#[cfg(test)]
mod tests;
