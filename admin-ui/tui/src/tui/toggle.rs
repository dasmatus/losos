//! One switch of the settings the panes own. The API writes it as a JSON
//! bool; in here it is a word, so a struct of them reads as what it means.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "bool", into = "bool")]
pub enum Toggle {
    #[default]
    Off,
    On,
}

impl Toggle {
    /// Whether the switch is on.
    #[must_use]
    pub fn on(self) -> bool {
        self == Toggle::On
    }
}

impl From<bool> for Toggle {
    fn from(on: bool) -> Toggle {
        if on {
            Toggle::On
        } else {
            Toggle::Off
        }
    }
}

impl From<Toggle> for bool {
    fn from(toggle: Toggle) -> bool {
        toggle.on()
    }
}
