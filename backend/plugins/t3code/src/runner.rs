//! The copies as the Machines page draws them, and the disks they left.

use crate::{Clean, Code, Console, Container, Docker, Fault, Life, Number, Settings, Tail};
use alloc::string::String;
use alloc::vec::Vec;
use losos_states::State;
use serde_json::{json, Value};

/// Why a disk was not deleted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// The box is set to run this copy, or has no such disk.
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
            Self::NotKept => "this copy is still set to run, or has no disk",
            Self::Busy => "this copy is still switching off, try again in a moment",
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

    /// `GET /api/t3code`. A blocked runner has no copies to show.
    #[must_use]
    pub fn report(&self) -> Value {
        let blocked = self.settings.blocked();
        let last = self.settings.last().filter(|_| blocked.is_none());
        let machines: Vec<Value> = last.map_or_else(Vec::new, |last| {
            let seen = self.docker.containers();
            let copy = |number| self.copy(number, seen.as_deref().ok());
            last.up_to().map(copy).collect()
        });
        json!({
            "enabled": self.settings.last().is_some(),
            "blocked": blocked.map(crate::Blocked::word),
            "machines": machines,
            "kept": self.kept().unwrap_or_default(),
        })
    }

    fn copy(&self, number: Number, seen: Option<&[Container]>) -> Value {
        let Some(seen) = seen else {
            return Self::row(number, State::Unavailable, None, None);
        };
        let life = seen.iter().find(|c| c.number() == number).map(|c| c.life());
        let row = match life {
            None | Some(Life::Between) => Ok(Self::row(number, State::Starting, None, None)),
            Some(Life::Running) => self.running(number),
            Some(Life::Ended) => self.docker.log(number, Tail::End).map(|log| {
                let problem = Clean::read(log.stderr()).last_words();
                Self::row(number, State::Failed, None, problem.as_deref())
            }),
        };
        row.unwrap_or_else(|fault| {
            let state = match fault {
                // Its unit replaced it since it was listed.
                Fault::Missing => State::Starting,
                Fault::Busy | Fault::Silent(_) => State::Unavailable,
            };
            Self::row(number, state, None, None)
        })
    }

    /// A machine that is up. Once it is connected the marker moves up its
    /// console, so a quiet end sends the plugin through all of it.
    fn running(&self, number: Number) -> Result<Value, Fault> {
        let read = |tail| {
            let log = self.docker.log(number, tail)?;
            Ok(Console::read(log.stdout()))
        };
        let said = match read(Tail::End)? {
            Console::Quiet => read(Tail::Whole)?,
            said => said,
        };
        Ok(match said {
            Console::Quiet => Self::row(number, State::Starting, None, None),
            Console::Waiting(code) => Self::row(number, State::Waiting, Some(&code), None),
            Console::Connected => Self::row(number, State::Ready, None, None),
        })
    }

    fn row(number: Number, state: State, code: Option<&Code>, problem: Option<&str>) -> Value {
        json!({
            "number": number,
            "state": state,
            "code": code.map(Code::as_str),
            "url": code.map(Code::url),
            "problem": problem,
        })
    }

    /// The copies that have a disk here and are not set to run.
    fn kept(&self) -> Result<Vec<Number>, Fault> {
        let mut kept = self.docker.volumes()?;
        kept.retain(|&number| !self.settings.runs(number));
        kept.sort_unstable();
        Ok(kept)
    }

    /// Delete a kept disk. The container that ended last still holds it, so
    /// that goes first; Docker refuses while one runs.
    ///
    /// # Errors
    /// The disk is not a kept one, its machine still runs, or Docker failed.
    pub fn remove(&self, number: Number) -> Result<(), Refused> {
        if !self.kept()?.contains(&number) {
            return Err(Refused::NotKept);
        }
        match self.docker.remove_container(number) {
            Ok(()) | Err(Fault::Missing) => {}
            Err(fault) => return Err(fault.into()),
        }
        Ok(self.docker.remove_volume(number)?)
    }
}

#[cfg(test)]
#[path = "runner_tests.rs"]
mod tests;
