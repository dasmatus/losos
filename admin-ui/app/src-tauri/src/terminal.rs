//! Opening `losos`, the terminal client, in the person's own terminal.

use std::path::Path;
use std::process::{Command, Stdio};

use losos::app::Program;
use tauri::{Manager, WebviewWindow};

use crate::desk::Desk;
use crate::setup::Setup;
use crate::{Failure, Start};

/// A terminal program and the arguments that come before what it runs.
pub(crate) struct Terminal(&'static str, &'static [&'static str]);

impl Terminal {
    /// The desktop's choice first, then the common ones.
    fn known() -> [Terminal; 10] {
        [
            Terminal("xdg-terminal-exec", &[]),
            Terminal("x-terminal-emulator", &["-e"]),
            Terminal("ghostty", &["-e"]),
            Terminal("kgx", &["--"]),
            Terminal("gnome-terminal", &["--"]),
            Terminal("konsole", &["-e"]),
            Terminal("kitty", &[]),
            Terminal("alacritty", &["-e"]),
            Terminal("foot", &[]),
            Terminal("xterm", &["-e"]),
        ]
    }

    fn command(&self, losos: &Path, url: &str) -> Command {
        let mut command = Command::new(self.0);
        command.args(self.1).arg(losos).args(["--host", url]);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        Program::own_environment(&mut command);
        command
    }

    /// The terminal client at the box the window is at; without one, or
    /// without `losos` or a terminal, the native page says what is missing.
    pub(crate) fn at(window: &WebviewWindow) {
        let opened = Setup::work(window)
            .and_then(|work| Terminal::open(work.program.path(), &work.place.url));
        if let Err(refused) = opened {
            Terminal::missing(window, refused);
        }
    }

    /// Say on the native page what is missing; `losos` is downloaded there.
    pub(crate) fn missing(window: &WebviewWindow, refused: Failure) {
        let desk = window.state::<Desk>();
        if let Some((_, visit)) = desk.place() {
            desk.change(visit, |view| view.problem = Some(refused));
        }
        Start::open(window.app_handle());
    }

    /// Open `losos` at the box `url` in the first terminal that starts.
    pub(crate) fn open(losos: &Path, url: &str) -> Result<(), Failure> {
        for terminal in Terminal::known() {
            if let Ok(mut child) = terminal.command(losos, url).spawn() {
                std::thread::spawn(move || child.wait());
                return Ok(());
            }
        }
        let said = losos::tr!("tui.app.noTerminal");
        Err(Failure::new("losos::app::terminal", said))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_terminal_runs_losos_at_the_box() {
        let command = Terminal("konsole", &["-e"]).command(Path::new("/x/losos"), "https://a");
        let args: Vec<_> = command.get_args().collect();
        assert_eq!(command.get_program(), "konsole");
        assert_eq!(args, ["-e", "/x/losos", "--host", "https://a"]);
    }
}
