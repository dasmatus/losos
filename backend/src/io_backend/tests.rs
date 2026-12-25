use super::*;
use crate::model::{Mode, Rebuild, RebuildState};
#[cfg(test)]
mod state_file;

mod browsing;
mod files;

fn tmpdir() -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "losos-io-test-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::create_dir_all(&d).unwrap();
    d
}

// ── the LAN browse, against a stand-in resolved ────────────────────────

/// How a stand-in resolved answers one `ResolveService` call: with this
/// message, or not at all (the connection is held until lososd hangs up).
type Answer = fn(&str) -> Option<&'static [u8]>;
