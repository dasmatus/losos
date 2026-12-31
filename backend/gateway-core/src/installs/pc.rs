//! One PC that asked to boot from the network.

use alloc::string::String;

use losos_states::State;
use serde::{Deserialize, Serialize};

/// What a PC says of itself in its boot request.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, new)]
pub struct Seen {
    /// The maker and the model, as the firmware has them.
    model: String,
}

impl Seen {
    /// At most 80 printable characters, since anyone on the network can send
    /// one.
    #[must_use]
    pub fn read(model: &str) -> Self {
        let shown = model.chars().filter(|letter| !letter.is_control());
        let short: String = shown.take(80).collect();
        Self::new(short.trim().into())
    }
}

/// How far the PC is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, set(seen, at, used))]
pub struct Pc {
    #[serde(flatten)]
    seen: Seen,
    /// When it last asked, in seconds since 1970.
    at: u64,
    /// [`State::Waiting`] for its installer or an admin, [`State::Accepted`],
    /// [`State::Done`] once its installer has the settings, or
    /// [`State::Declined`].
    state: State,
    /// Its installer found something on its disks, so an admin has to accept
    /// it first. One with empty disks needs nobody.
    #[serde(default)]
    used: bool,
    /// The box whose image and settings it gets.
    #[serde(default)]
    from: Option<String>,
}

impl Pc {
    pub(super) fn waiting(seen: Seen, at: u64) -> Self {
        Self {
            seen,
            at,
            state: State::Waiting,
            used: false,
            from: None,
        }
    }

    pub(super) fn accept(&mut self, from: &str) {
        self.state = State::Accepted;
        self.from = Some(from.into());
    }

    pub(super) fn decline(&mut self) {
        self.state = State::Declined;
        self.from = None;
    }

    /// The installer took the settings of the box `from`: the next network
    /// boot goes to the disk and installs nothing again.
    pub(super) fn finish(&mut self, from: &str) {
        self.state = State::Done;
        self.from = Some(from.into());
    }
}
