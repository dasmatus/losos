//! The environment every git runs with.

use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

/// No system or user configuration of the box leaks in, git never asks a
/// question on a terminal, and messages are in English so the few that are
/// read back parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Environment {
    /// `HOME` for git: the state directory.
    pub home: String,
    /// The server's own `PATH`.
    pub path: String,
    /// `core.hooksPath`, when git runs hooks.
    pub hooks: Option<String>,
}

impl Environment {
    /// The whole environment, on top of an empty one.
    #[must_use]
    pub fn pairs(self) -> Vec<(&'static str, String)> {
        let mut pairs = vec![
            ("HOME", self.home),
            ("PATH", self.path),
            ("GIT_CONFIG_NOSYSTEM", "1".to_string()),
            ("GIT_TERMINAL_PROMPT", "0".to_string()),
            ("LC_ALL", "C".to_string()),
        ];
        if let Some(hooks) = self.hooks {
            pairs.push(("GIT_CONFIG_COUNT", "1".to_string()));
            pairs.push(("GIT_CONFIG_KEY_0", "core.hooksPath".to_string()));
            pairs.push(("GIT_CONFIG_VALUE_0", hooks));
        }
        pairs
    }
}

#[cfg(test)]
mod tests {
    use super::Environment;

    #[test]
    fn hooks_are_set_only_where_they_run() {
        let plain = Environment {
            home: "/state".into(),
            path: "/bin".into(),
            hooks: None,
        };
        let hooked = Environment {
            hooks: Some("/hooks".into()),
            ..plain.clone()
        };
        assert_eq!(plain.pairs().len(), 5);
        let pairs = hooked.pairs();
        assert_eq!(pairs.len(), 8);
        assert_eq!(pairs[7], ("GIT_CONFIG_VALUE_0", "/hooks".into()));
    }
}
