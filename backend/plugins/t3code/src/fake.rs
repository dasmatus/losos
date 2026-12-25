//! Docker for the tests.

use crate::{Container, Docker, Fault, Frames, Life, Number, Refused, Runner, Settings, Tail};
use alloc::string::{String, ToString};
use alloc::{rc::Rc, vec::Vec};
use core::cell::RefCell;
use serde_json::Value;

/// A Docker in memory: containers with their console, and disks.
#[derive(Default)]
pub(crate) struct Fake {
    containers: Vec<(u64, Life, Frames)>,
    volumes: Vec<u64>,
    down: bool,
    done: Rc<RefCell<Vec<String>>>,
}

impl Fake {
    pub(crate) fn with(mut self, number: u64, life: Life, stdout: &str, stderr: &str) -> Self {
        let log = Frames::new(stdout.into(), stderr.into());
        self.containers.push((number, life, log));
        self
    }

    pub(crate) fn disks(mut self, volumes: &[u64]) -> Self {
        self.volumes = volumes.to_vec();
        self
    }

    /// The same one, not answering.
    pub(crate) fn silent(mut self) -> Self {
        self.down = true;
        self
    }

    fn up(&self) -> Result<(), Fault> {
        let silent = || Fault::Silent("no socket".to_string());
        (!self.down).then_some(()).ok_or_else(silent)
    }

    pub(crate) fn report(self, machines: Option<&str>, blocked: Option<&str>) -> Value {
        Runner::new(Settings::read(machines, blocked), self).report()
    }

    /// Remove `number` on a box that runs two copies; the answer and what
    /// Docker was told.
    pub(crate) fn remove(self, number: u64) -> (Result<(), Refused>, Vec<String>) {
        let done = Rc::clone(&self.done);
        let runner = Runner::new(Settings::read(Some("2"), None), self);
        (runner.remove(Number::new(number).unwrap()), done.take())
    }
}

impl Docker for Fake {
    fn containers(&self) -> Result<Vec<Container>, Fault> {
        self.up()?;
        let seen = self
            .containers
            .iter()
            .map(|&(number, life, _)| Container::new(Number::new(number).unwrap(), life));
        Ok(seen.collect())
    }

    fn volumes(&self) -> Result<Vec<Number>, Fault> {
        self.up()?;
        Ok(self
            .volumes
            .iter()
            .copied()
            .filter_map(Number::new)
            .collect())
    }

    /// The end of a log is its last three lines here.
    fn log(&self, number: Number, tail: Tail) -> Result<Frames, Fault> {
        let own = |c: &&(u64, Life, Frames)| Number::new(c.0) == Some(number);
        let (.., log) = self.containers.iter().find(own).cloned().unwrap();
        if tail == Tail::End {
            let text = core::str::from_utf8(log.stdout()).unwrap();
            let mut last: Vec<&str> = text.lines().rev().take(3).collect();
            last.reverse();
            return Ok(Frames::new(
                last.join("\n").into_bytes(),
                log.stderr().to_vec(),
            ));
        }
        Ok(log)
    }

    fn remove_container(&self, number: Number) -> Result<(), Fault> {
        let seen = self.containers()?;
        let life = seen.iter().find(|c| c.number() == number).map(|c| c.life());
        match life {
            None => Err(Fault::Missing),
            Some(Life::Running) => Err(Fault::Busy),
            Some(_) => {
                self.done.borrow_mut().push("container".to_string());
                Ok(())
            }
        }
    }

    fn remove_volume(&self, number: Number) -> Result<(), Fault> {
        self.done.borrow_mut().push(number.name());
        Ok(())
    }
}
