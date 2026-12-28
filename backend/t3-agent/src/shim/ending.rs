//! Ending as the agent did.

use std::os::unix::process::CommandExt as _;
use std::process::{Command, ExitCode};

use losos_t3_core::Exit;
use rustix::process::{getpid, kill_process, Signal};

/// How the shim ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ending {
    Code(u8),
    /// By a signal this process may have caught until now.
    Signal(i32),
    /// By a signal nobody catches any more.
    Now(i32),
}

impl From<Exit> for Ending {
    fn from(exit: Exit) -> Self {
        match exit {
            // The kernel keeps no more than these eight bits either.
            Exit::Code(code) => Self::Code(code.to_le_bytes()[0]),
            Exit::Signal(signal) => Self::Signal(signal),
        }
    }
}

impl Ending {
    /// Whether this process was started by [`Self::take`] only to end.
    pub(crate) fn asked(program: &str, arguments: &[String]) -> Option<Self> {
        let [word, signal] = arguments else {
            return None;
        };
        (program == "losos-t3-shim" && word == "end")
            .then(|| signal.parse().ok().map(Self::Now))
            .flatten()
    }

    /// End. A signal's handlers are gone once another program took this
    /// process over, so the shim takes itself over and then sends it.
    pub(crate) fn take(self) -> ExitCode {
        match self {
            Self::Code(code) => ExitCode::from(code),
            Self::Signal(number) => {
                let error = Command::new("/proc/self/exe")
                    .arg0("losos-t3-shim")
                    .args(["end", &number.to_string()])
                    .exec();
                eprintln!("losos-t3-shim: {error}");
                Self::after(number)
            }
            Self::Now(number) => {
                // Rust catches the signals of a bad memory access once, to
                // look for a stack that is full, and then lets go of them.
                for signal in [Signal::from_named_raw(number); 2].into_iter().flatten() {
                    let _ = kill_process(getpid(), signal);
                }
                Self::after(number)
            }
        }
    }

    /// The code a shell gives such an end.
    fn after(signal: i32) -> ExitCode {
        ExitCode::from(128_u8.wrapping_add(signal.to_le_bytes()[0]))
    }
}
