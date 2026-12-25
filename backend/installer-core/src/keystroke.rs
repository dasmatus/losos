//! Waiting for a key on the boot screen. Plymouth reads the keyboard while it
//! draws, so keys come from `plymouth watch-keystroke`, never from stdin.

use alloc::format;
use alloc::string::String;
use core::time::Duration;

/// What the wait does next while no key has come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitStep {
    /// Nothing: look again shortly.
    Look,
    /// Tell the screen how much time is left.
    Tick(Duration),
    /// Time is up: take the watch back rather than only killing the client,
    /// or plymouthd would keep the trigger and swallow a later key press.
    /// The client then exits by itself, or with a key that beat this.
    TakeBack,
    /// The client did not exit after the watch was taken back: end it.
    End,
}

/// One wait for a key. Times are counted from its start.
#[derive(Debug, Clone, Default)]
pub struct KeyWait {
    timeout: Option<Duration>,
    ticked: Option<u64>,
    taken_back: Option<Duration>,
}

impl KeyWait {
    /// A wait of at most `timeout`, or one without an end.
    #[must_use]
    pub fn new(timeout: Option<Duration>) -> Self {
        Self {
            timeout,
            ..Self::default()
        }
    }

    /// Plymouth's option for the keys to wait for, none for any key.
    #[must_use]
    pub fn keys_arg(keys: Option<&str>) -> Option<String> {
        keys.map(|keys| format!("--keys={keys}"))
    }

    /// The step at `waited`. A tick comes about once a second.
    pub fn next(&mut self, waited: Duration) -> WaitStep {
        match (self.timeout, self.taken_back) {
            (Some(timeout), None) if waited >= timeout => WaitStep::TakeBack,
            (Some(timeout), None) => {
                let secs = waited.as_secs();
                if self.ticked == Some(secs) {
                    return WaitStep::Look;
                }
                self.ticked = Some(secs);
                WaitStep::Tick(timeout.saturating_sub(waited))
            }
            (_, Some(at)) if waited.saturating_sub(at) > Duration::from_secs(2) => WaitStep::End,
            _ => WaitStep::Look,
        }
    }

    /// The watch was taken back at `at`.
    pub fn taken_back(&mut self, at: Duration) {
        self.taken_back = Some(at);
    }
}

#[cfg(test)]
mod tests;
