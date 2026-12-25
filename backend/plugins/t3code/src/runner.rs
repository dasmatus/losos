//! The machine as the Machines page draws it, and the disk it left.

use crate::{Clean, Console, Docker, Fault, Life, Settings, Tail};
use alloc::string::String;
use losos_states::State;
use serde_json::{json, Value};

/// Why a disk was not deleted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// T3 Code is on, or there is no disk.
    NotKept,
    /// Its machine has not switched off yet.
    Busy,
    /// Docker's words, for the journal.
    Docker(String),
}

impl Refused {
    #[must_use]
    pub fn status(&self) -> u16 {
        match self {
            Self::NotKept | Self::Busy => 409,
            Self::Docker(_) => 503,
        }
    }

    #[must_use]
    pub fn message(&self) -> &'static str {
        match self {
            Self::NotKept => "T3 Code is still on, or left no disk",
            Self::Busy => "the machine is still switching off, try again in a moment",
            Self::Docker(_) => "Docker did not delete the disk, try again in a moment",
        }
    }
}

impl From<Fault> for Refused {
    fn from(fault: Fault) -> Self {
        match fault {
            Fault::Missing => Self::NotKept,
            Fault::Busy => Self::Busy,
            Fault::Silent(why) => Self::Docker(why),
        }
    }
}

/// The runner on one box.
#[derive(Debug, Clone, Copy)]
pub struct Runner<D> {
    settings: Settings,
    docker: D,
}

impl<D: Docker> Runner<D> {
    #[must_use]
    pub fn new(settings: Settings, docker: D) -> Self {
        Self { settings, docker }
    }

    /// `GET /api/t3code`. There is no machine to show while it is off or
    /// blocked, and its disk is one to delete only while it is off.
    #[must_use]
    pub fn report(&self) -> Value {
        json!({
            "enabled": self.settings.enabled(),
            "blocked": self.settings.blocked().map(crate::Blocked::word),
            "machine": self.settings.runs().then(|| self.machine()),
            "kept": self.kept().unwrap_or_default(),
        })
    }

    fn machine(&self) -> Value {
        let (state, problem) = self.stands().unwrap_or_else(|fault| {
            let state = match fault {
                // Its unit has not made it yet, or replaces it.
                Fault::Missing => State::Starting,
                Fault::Busy | Fault::Silent(_) => State::Unavailable,
            };
            (state, None)
        });
        json!({ "state": state, "problem": problem })
    }

    fn stands(&self) -> Result<(State, Option<String>), Fault> {
        Ok(match self.docker.life()? {
            // The worker says it once, so the rest of the console moves it up.
            Life::Running if self.says(Tail::End)? || self.says(Tail::Whole)? => {
                (State::Ready, None)
            }
            Life::Between | Life::Running => (State::Starting, None),
            Life::Ended => {
                let log = self.docker.log(Tail::End)?;
                (State::Failed, Clean::read(log.stderr()).last_words())
            }
        })
    }

    fn says(&self, tail: Tail) -> Result<bool, Fault> {
        let log = self.docker.log(tail)?;
        Ok(Console::new(log.stdout()).takes_agents())
    }

    /// Whether T3 Code is off and its disk still here.
    fn kept(&self) -> Result<bool, Fault> {
        Ok(!self.settings.enabled() && self.docker.has_disk()?)
    }

    /// Delete the kept disk. The container that ended last still holds it,
    /// so that goes first; Docker refuses while one runs.
    ///
    /// # Errors
    /// There is no kept disk, the machine still runs, or Docker failed.
    pub fn remove(&self) -> Result<(), Refused> {
        if !self.kept()? {
            return Err(Refused::NotKept);
        }
        match self.docker.remove_container() {
            Ok(()) | Err(Fault::Missing) => {}
            Err(fault) => return Err(fault.into()),
        }
        Ok(self.docker.remove_disk()?)
    }
}

#[cfg(test)]
#[path = "runner_tests.rs"]
mod tests;
