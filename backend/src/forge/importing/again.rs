//! Asking GitHub again, since one answer that never came is no reason to
//! give up an import of an hour.

use super::under_way::Going;
use super::Stop;
use losos_forge_core::github::Trouble;
use std::time::Duration;

/// How long an import goes on asking the same question.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub(super) struct Again<'a> {
    going: &'a Going,
    /// One unit of what [`Trouble::wait`] says.
    patience: Duration,
}

impl Again<'_> {
    /// The answer to `question`, asked until it comes, nothing more can be
    /// hoped for, or nobody wants it any more.
    pub(super) fn ask<T>(&self, question: impl Fn() -> Result<T, Trouble>) -> Result<T, Stop> {
        let mut times = 0;
        loop {
            let trouble = match question() {
                Ok(answer) => return Ok(answer),
                Err(trouble) => trouble,
            };
            times += 1;
            let units = trouble.wait(times).ok_or(Stop::Said(trouble))?;
            self.pause(self.patience * units)?;
        }
    }

    /// Wait, but no longer than somebody wants the answer.
    fn pause(&self, mut left: Duration) -> Result<(), Stop> {
        while !left.is_zero() {
            if self.going.is_called_off() {
                return Err(Stop::CalledOff);
            }
            let nap = left.min(Duration::from_millis(250));
            std::thread::sleep(nap);
            left -= nap;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
