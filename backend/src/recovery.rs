//! Where the recovery code is kept on the box. What a code is, and when one
//! is minted, is `losos-state-core`'s (`recovery`).

// What the code does not do. A re-imaged box looks to the edge like a stranger
// claiming a known host name, but the code is no answer to that: the edge's
// `/cluster/join` already deletes the caller's stale node before it hands back
// a mesh token, and knows the box by its proxy token. All the code could still
// buy is re-issuing that token to an owner who kept no copy, over an
// unauthenticated route: another feature with another threat model, not built.
//
// The code's one consumer is backups (`crate::backup`): it is the repository's
// password. No TPM copy is kept, since a box may have no TPM and a reinstall is
// when one is likely cleared. There is no rotation: it would make the owner's
// written copy worthless.
//
// The route that returns the code is behind the ordinary sign-in and nothing
// more: `POST /api/apply` already runs Nix as root for the same caller, so a
// harder gate here would cost the owner and stop nobody.

use std::path::PathBuf;

pub use losos_state_core::recovery::{Code, CodeStore, Ensure, MemoryStore, MintReason, Recovery};

/// Environment variable `modules/recovery.nix` points at the code file with.
pub const RECOVERY_FILE_ENV: &str = "LOSOS_RECOVERY_FILE";

/// Where the code lives when the environment says nothing: beside the box's
/// other secrets, in a directory that survives the reboot of a tmpfs root.
pub const DEFAULT_RECOVERY_FILE: &str = "/var/secrets/losos-recovery-code";

/// The code file's path, from `$LOSOS_RECOVERY_FILE` or the default.
pub(crate) fn code_file() -> PathBuf {
    code_file_from(std::env::var(RECOVERY_FILE_ENV).ok().as_deref())
}

/// [`code_file`]'s rule, with the environment passed in. A blank value
/// counts as unset: a unit that writes `LOSOS_RECOVERY_FILE=` meant to leave
/// the default alone.
#[must_use]
pub fn code_file_from(raw: Option<&str>) -> PathBuf {
    match raw.map(str::trim) {
        Some(path) if !path.is_empty() => PathBuf::from(path),
        _ => PathBuf::from(DEFAULT_RECOVERY_FILE),
    }
}
