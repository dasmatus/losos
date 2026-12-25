//! The box's name in the text of `modules/overrides.nix`.

use super::HostName;
use crate::overrides::Overrides;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

impl HostName {
    /// The name `overrides.nix` assigns, or the stock one when it assigns none.
    #[must_use]
    pub fn read_from(overrides: &str) -> Self {
        Self(Overrides::new(overrides).settings().host_name().clone())
    }

    /// `overrides` with its `losos.hostName` line set to this name: in place,
    /// or before the closing brace when the file has none.
    #[must_use]
    pub fn write_into(&self, overrides: &str) -> String {
        let named = format!("  losos.hostName = \"{}\";", self.0);
        let mut lines: Vec<String> = overrides.lines().map(str::to_string).collect();
        match lines
            .iter()
            .position(|line| Overrides::new(line).lookup("hostName").is_some())
        {
            Some(index) => lines[index] = named,
            None => match lines.iter().rposition(|line| line.trim() == "}") {
                Some(index) => lines.insert(index, named),
                None => lines.push(named),
            },
        }
        let mut out = lines.join("\n");
        if overrides.ends_with('\n') {
            out.push('\n');
        }
        out
    }

    /// The settings a mesh shares ([`crate::autoprovision`]): everything but
    /// the name, which stays each box's own. The stock name stands in for it.
    #[must_use]
    pub fn shared_view(overrides: &str) -> String {
        Self::stock().write_into(overrides)
    }

    /// The mesh's settings with this box's own name kept.
    #[must_use]
    pub fn keep_in(overrides: &str, own: &str) -> String {
        Self::read_from(own).write_into(overrides)
    }
}
