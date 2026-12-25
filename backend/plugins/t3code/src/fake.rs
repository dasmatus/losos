//! Docker for the tests.

use crate::{Docker, Fault, Frames, Life, Refused, Runner, Settings, Tail};
use alloc::rc::Rc;
use alloc::string::ToString;
use alloc::vec::Vec;
use core::cell::RefCell;
use serde_json::Value;

/// A Docker in memory, with at most one container and one disk.
#[derive(Default)]
pub(crate) struct Fake {
    container: Option<(Life, Frames)>,
    disk: bool,
    down: bool,
    done: Rc<RefCell<Vec<&'static str>>>,
}

impl Fake {
    pub(crate) fn with(mut self, life: Life, stdout: &str, stderr: &str) -> Self {
        self.container = Some((life, Frames::new(stdout.into(), stderr.into())));
        self
    }

    pub(crate) fn disk(mut self) -> Self {
        self.disk = true;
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

    pub(crate) fn report(self, enabled: bool, blocked: Option<&str>) -> Value {
        Runner::new(Self::settings(enabled, blocked), self).report()
    }

    /// Remove the disk; the answer and what Docker was told.
    pub(crate) fn remove(self, enabled: bool) -> (Result<(), Refused>, Vec<&'static str>) {
        let done = Rc::clone(&self.done);
        let answer = Runner::new(Self::settings(enabled, None), self).remove();
        (answer, done.take())
    }

    fn settings(enabled: bool, blocked: Option<&str>) -> Settings {
        Settings::read(enabled.then_some("1"), blocked)
    }
}

impl Docker for Fake {
    fn life(&self) -> Result<Life, Fault> {
        self.up()?;
        let container = self.container.as_ref().ok_or(Fault::Missing)?;
        Ok(container.0)
    }

    fn has_disk(&self) -> Result<bool, Fault> {
        self.up().map(|()| self.disk)
    }

    /// The end of a log is its last three lines here.
    fn log(&self, tail: Tail) -> Result<Frames, Fault> {
        self.up()?;
        let (_, log) = self.container.clone().ok_or(Fault::Missing)?;
        if tail == Tail::Whole {
            return Ok(log);
        }
        let text = core::str::from_utf8(log.stdout()).unwrap();
        let mut last: Vec<&str> = text.lines().rev().take(3).collect();
        last.reverse();
        let end = last.join("\n").into_bytes();
        Ok(Frames::new(end, log.stderr().to_vec()))
    }

    fn remove_container(&self) -> Result<(), Fault> {
        if self.life()? == Life::Running {
            return Err(Fault::Busy);
        }
        self.done.borrow_mut().push("container");
        Ok(())
    }

    fn remove_disk(&self) -> Result<(), Fault> {
        self.done.borrow_mut().push("disk");
        Ok(())
    }
}
