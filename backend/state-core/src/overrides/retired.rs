//! Settings an older box may still assign and this build no longer has.

use super::{Line, Overrides};
use alloc::string::String;
use alloc::vec::Vec;

/// Options the box no longer has. `modules/options*.nix` accept and ignore
/// them, so an old file still evaluates; lososd drops their lines whenever
/// it writes the file, and the gate does not hold them against an Apply.
pub struct Retired;

impl Retired {
    /// Whether `key`, without `losos.`, is a retired option.
    #[must_use]
    pub fn holds(key: &str) -> bool {
        [
            "keyring.",
            "aio.",
            "proxy.bootstrapTokenFile",
            "proxy.noisePublicKeyFile",
            "proxy.rathole.",
            "cache.ghcr.ephemeral",
            "tag.t3Bin",
            "tag.lososdBin",
            "tag.opencodeBin",
            "tag.spillover",
            "cluster.kubeletPort",
            "cluster.k3s.",
            "cluster.rke2.",
            "hardening.apparmor",
            "t3code.machines",
            "identity.rqlite.enable",
        ]
        .iter()
        .any(|prefix| key.starts_with(prefix))
            || key.split('.').any(|part| part == "skypilot")
    }
}

impl Overrides<'_> {
    /// The body without the lines that assign only retired options.
    #[must_use]
    pub fn without_retired(self) -> String {
        let kept = |line: &&str| {
            let mut keys = Line::new(line)
                .statements()
                .into_iter()
                .filter_map(|statement| Line::new(statement).assignment())
                .map(|(key, _)| key)
                .peekable();
            keys.peek().is_none() || !keys.all(|key| Retired::holds(&key))
        };
        let mut out = self.0.lines().filter(kept).collect::<Vec<_>>().join("\n");
        if self.0.ends_with('\n') {
            out.push('\n');
        }
        out
    }
}
