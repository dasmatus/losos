//! Syncing that starts with the person's session and needs no window: a
//! systemd user unit on Linux, a launch agent on macOS, the session's Run
//! key on Windows. `losos` starts itself this way, and the `LosOS` app does
//! where there is no `losos`.

mod session;
mod words;

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use sha2::{Digest, Sha256};

use crate::problem::{Problem, Result};
use crate::tr;

/// The program that syncs in the background with one box.
#[derive(Debug, Clone)]
pub struct Background {
    /// `us.dasmat.losos.sync-<box>`, one for each box.
    name: String,
    program: PathBuf,
    arguments: Vec<String>,
    config: PathBuf,
}

impl Background {
    /// `program` with `arguments`, for the box at `url`.
    ///
    /// # Errors
    /// Without a home folder.
    pub fn new(
        url: &str,
        program: &Path,
        arguments: &[&str],
        env: &HashMap<String, String>,
    ) -> Result<Background> {
        let var = |name: &str| env.get(name).filter(|value| !value.is_empty());
        let home = var("HOME")
            .or_else(|| var("USERPROFILE"))
            .map(PathBuf::from);
        let home =
            home.ok_or_else(|| Problem::new("losos::sync::background", tr!("tui.sync.noHome")))?;
        let config = if cfg!(target_os = "macos") {
            home.join("Library/LaunchAgents")
        } else {
            var("XDG_CONFIG_HOME")
                .map_or_else(|| home.join(".config"), PathBuf::from)
                .join("systemd/user")
        };
        Ok(Background {
            name: format!(
                "us.dasmat.losos.sync-{}",
                &hex::encode(Sha256::digest(url))[..8]
            ),
            program: program.to_path_buf(),
            arguments: arguments.iter().map(ToString::to_string).collect(),
            config,
        })
    }

    /// Start it now and with every session.
    ///
    /// # Errors
    /// When the session's own service manager refuses.
    pub fn on(&self) -> Result<()> {
        if cfg!(windows) {
            let line = self.windows_line();
            let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
            Background::ask("reg", &["add", key, "/v", &self.name, "/d", &line, "/f"])?;
            return Background::apart(&self.program, &self.arguments)
                .map_err(|error| Background::refused(&error));
        }
        fs::create_dir_all(&self.config).map_err(|error| Background::refused(&error))?;
        let file = self.file();
        let text = file.to_string_lossy().into_owned();
        if cfg!(target_os = "macos") {
            fs::write(&file, self.agent()).map_err(|error| Background::refused(&error))?;
            let _ = Background::ask("launchctl", &["unload", &text]);
            return Background::ask("launchctl", &["load", "-w", &text]);
        }
        fs::write(&file, self.unit()).map_err(|error| Background::refused(&error))?;
        let unit = format!("{}.service", self.name);
        Background::ask("systemctl", &["--user", "daemon-reload"])?;
        Background::ask("systemctl", &["--user", "enable", &unit])?;
        Background::ask("systemctl", &["--user", "restart", &unit])
    }

    /// Stop it, now and for later sessions.
    ///
    /// # Errors
    /// When the session's own service manager refuses.
    pub fn off(&self) -> Result<()> {
        if !self.is_on() {
            return Ok(());
        }
        if cfg!(windows) {
            let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
            return Background::ask("reg", &["delete", key, "/v", &self.name, "/f"]);
        }
        let file = self.file();
        if cfg!(target_os = "macos") {
            Background::ask("launchctl", &["unload", "-w", &file.to_string_lossy()])?;
        } else {
            let unit = format!("{}.service", self.name);
            Background::ask("systemctl", &["--user", "disable", "--now", &unit])?;
        }
        fs::remove_file(file).map_err(|error| Background::refused(&error))
    }

    #[must_use]
    pub fn is_on(&self) -> bool {
        if cfg!(windows) {
            let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
            return Background::ask("reg", &["query", key, "/v", &self.name]).is_ok();
        }
        self.file().exists()
    }

    fn file(&self) -> PathBuf {
        let end = if cfg!(target_os = "macos") {
            "plist"
        } else {
            "service"
        };
        self.config.join(format!("{}.{end}", self.name))
    }

    /// Start `program` on its own; it outlives this one.
    fn apart(program: &Path, arguments: &[String]) -> io::Result<()> {
        Command::new(program)
            .args(arguments)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(drop)
    }

    fn ask(program: &str, arguments: &[&str]) -> Result<()> {
        let answer = Command::new(program)
            .args(arguments)
            .stdin(Stdio::null())
            .output()
            .map_err(|error| {
                let said = tr!("tui.sync.noManager", program = program);
                Problem::new("losos::sync::background", said).help(error.to_string())
            })?;
        if answer.status.success() {
            return Ok(());
        }
        let said = String::from_utf8_lossy(&answer.stderr).trim().to_string();
        let what = tr!("tui.sync.noManager", program = program);
        Err(Problem::new("losos::sync::background", what).help(said))
    }

    fn refused(error: &io::Error) -> Problem {
        Problem::new("losos::sync::background", error.to_string())
    }
}
