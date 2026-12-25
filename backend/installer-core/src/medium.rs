//! What the installer uses when the medium's environment says nothing.

use alloc::string::{String, ToString};

/// A default of the install, and the variable that overrides it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediumDefault {
    /// The upstream to install from (`LOSOS_FLAKE_URL`).
    FlakeUrl,
    /// Where the flake is cloned to (`LOSOS_FLAKE_WORK`).
    FlakeWork,
    /// The LUKS keyfile for the unattended path (`LOSOS_KEYFILE`).
    Keyfile,
    /// Where the target file goes inside the clone.
    TargetRel,
    /// Where `--disko-script` writes the rendered target.
    EmitFile,
}

impl MediumDefault {
    /// The value.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::FlakeUrl => "https://github.com/dasmatus/losos.git",
            Self::FlakeWork => "/tmp/losos-flake",
            Self::Keyfile => "/etc/keys/persist-keyfile",
            Self::TargetRel => "modules/install-target.nix",
            Self::EmitFile => "/tmp/losos-install-target.nix",
        }
    }
}

/// A variable that is unset when it is blank.
pub struct Setting;

impl Setting {
    /// The value as it was written.
    #[must_use]
    pub fn verbatim(value: Option<String>) -> Option<String> {
        value.filter(|text| !text.trim().is_empty())
    }

    /// The value without the space around it.
    #[must_use]
    pub fn trimmed(value: Option<String>) -> Option<String> {
        value
            .map(|text| text.trim().to_string())
            .filter(|text| !text.is_empty())
    }
}

#[cfg(test)]
mod tests;
