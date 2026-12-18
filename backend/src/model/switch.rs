//! One on/off option of [`super::Settings`], on the wire as a plain bool.

use serde::{Deserialize, Serialize};

/// An option that is on or off; each keeps its own field and name.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "bool", into = "bool")]
pub enum Switch {
    #[default]
    Off,
    On,
}

impl Switch {
    /// Whether the option is on.
    #[must_use]
    pub fn on(self) -> bool {
        self == Self::On
    }
}

impl From<bool> for Switch {
    fn from(on: bool) -> Self {
        if on {
            Self::On
        } else {
            Self::Off
        }
    }
}

impl From<Switch> for bool {
    fn from(switch: Switch) -> Self {
        switch.on()
    }
}
