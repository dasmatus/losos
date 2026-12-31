//! The pause before the installer medium erases the disks. Nobody has to
//! answer it, and a key cancels the install.

use losos_ctl::installer::Options;
use losos_ctl::installer_io::{log_line, Splash};
use losos_installer_core::screen::Countdown;
use rustix::event::{poll, PollFd, PollFlags, Timespec};
use std::io::{IsTerminal, Write};
use std::process::ExitCode;
use std::time::{Duration, Instant};

/// Who can see the countdown, and on what.
pub(super) enum Gate {
    /// The medium's boot screen.
    Panel(Splash),
    /// A terminal with somebody's keyboard.
    Terminal,
}

impl Gate {
    /// Count down before `opts` erases its disks. `Some` is how the program
    /// ends because somebody cancelled. Only on the installer medium, and
    /// not where no one is there to see it: a script, or a PC installed over
    /// the network, whose disks were empty or whose erase was accepted.
    pub(super) fn hold(
        opts: &mut Options,
        splash: Option<Splash>,
        unattended: bool,
    ) -> Option<ExitCode> {
        let on_medium = std::env::var_os("LOSOS_INSTALLER_ISO").is_some();
        if !on_medium || unattended || opts.emit_target().is_some() {
            return None;
        }
        let gate = Self::of(splash)?;
        // Without a disk to name, the install itself says what is wrong.
        let countdown = Countdown::new(opts.settle_drives().ok()?);
        if !gate.cancelled(&countdown) {
            return None;
        }
        log_line(Countdown::cancelled_line());
        gate.leave();
        Some(ExitCode::FAILURE)
    }

    fn of(splash: Option<Splash>) -> Option<Self> {
        let terminal = std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
        splash
            .map(Self::Panel)
            .or_else(|| terminal.then_some(Self::Terminal))
    }

    /// Wait the countdown out. True once somebody cancelled it.
    fn cancelled(&self, countdown: &Countdown) -> bool {
        let deadline = Instant::now() + Countdown::length();
        let pressed = match self {
            Self::Panel(splash) => {
                log_line(&countdown.log_line("any key"));
                splash.show(&countdown.rows(Countdown::length()));
                let tick = |left| splash.show(&countdown.rows(left));
                splash
                    .key(None, Some(Countdown::length()), tick)
                    .is_some()
            }
            Self::Terminal => {
                log_line(&countdown.log_line("Enter"));
                Self::line_before(deadline)
            }
        };
        if !pressed {
            // A keyboard that cannot be read must not shorten the wait.
            std::thread::sleep(deadline.saturating_duration_since(Instant::now()));
        }
        pressed
    }

    /// Whether a line is typed before `deadline`. poll(2) and not a reader
    /// thread, which would go on reading the terminal the install's own
    /// programs inherit.
    fn line_before(deadline: Instant) -> bool {
        let stdin = std::io::stdin();
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                println!();
                return false;
            }
            print!("\r{:>2} s ", Countdown::seconds(left));
            let _ = std::io::stdout().flush();
            let Ok(wait) = Timespec::try_from(left.min(Duration::from_secs(1))) else {
                return false;
            };
            match poll(&mut [PollFd::new(&stdin, PollFlags::IN)], Some(&wait)) {
                // A signal is not an answer.
                Ok(0) | Err(rustix::io::Errno::INTR) => {}
                Ok(_) => return stdin.read_line(&mut String::new()).is_ok_and(|n| n > 0),
                Err(_) => return false,
            }
        }
    }

    /// The last screen: on the panel a key restarts the machine. A terminal
    /// goes back to its shell.
    fn leave(&self) {
        if let Self::Panel(splash) = self {
            splash.show(&Countdown::cancelled());
            splash.key(None, None, |_| {});
            let _ = std::process::Command::new("systemctl")
                .arg("reboot")
                .status();
        }
    }
}
