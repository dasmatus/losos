//! The app started with the person's session, in the tray alone, for as
//! long as syncing is on: an autostart entry on Linux, the Run key on
//! Windows, a launch agent on macOS, and in a Flatpak the portal's.

#[cfg(target_os = "linux")]
mod portal;

use std::path::PathBuf;

use tauri::AppHandle;

use crate::resident::Report;

pub(crate) struct Login;

impl Login {
    /// Have the session start the app from now on, or no longer. `first` is
    /// true once, when the app starts.
    pub(crate) fn settle(app: &AppHandle, on: bool, first: bool) {
        #[cfg(target_os = "linux")]
        if crate::sandbox::Sandbox::here() {
            // Not to run in the background is nothing to ask a person about.
            if on || !first {
                portal::Portal::settle(app, on);
            }
            return;
        }
        let _ = first;
        if let Err(error) = Login::write(app, on) {
            eprintln!("losos: starting with the session: {error}");
        }
    }

    /// Tell the desktop how syncing is doing, where it lists the Flatpaks
    /// that run without a window.
    pub(crate) fn says(report: &Report) {
        #[cfg(target_os = "linux")]
        if crate::sandbox::Sandbox::here() {
            portal::Portal::says(&report.lines().join(", "));
        }
        let _ = report;
    }

    /// The program to start: the `AppImage` itself, not what it unpacked.
    fn program() -> std::io::Result<PathBuf> {
        std::env::var_os("APPIMAGE").map_or_else(std::env::current_exe, |file| Ok(file.into()))
    }

    #[cfg(not(windows))]
    fn write(app: &AppHandle, on: bool) -> Result<(), Box<dyn std::error::Error>> {
        use tauri::Manager;
        let folder = if cfg!(target_os = "macos") {
            app.path().home_dir()?.join("Library/LaunchAgents")
        } else {
            app.path().config_dir()?.join("autostart")
        };
        let end = if cfg!(target_os = "macos") {
            "plist"
        } else {
            "desktop"
        };
        let file = folder.join(format!("us.dasmat.losos.companion.{end}"));
        if !on {
            let gone = std::fs::remove_file(file);
            return match gone {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.into()),
                _ => Ok(()),
            };
        }
        let said = Login::entry(&Login::program()?.to_string_lossy());
        // A desktop's own settings turn an entry off with a line added to it.
        let kept = std::fs::read_to_string(&file).unwrap_or_default();
        if kept.contains(said.trim_end()) {
            return Ok(());
        }
        std::fs::create_dir_all(folder)?;
        Ok(std::fs::write(file, said)?)
    }

    #[cfg(windows)]
    fn write(_app: &AppHandle, on: bool) -> Result<(), Box<dyn std::error::Error>> {
        use std::os::windows::process::CommandExt;
        let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
        let mut asked = std::process::Command::new("reg");
        if on {
            let line = format!("\"{}\" --tray", Login::program()?.display());
            asked.args(["add", key, "/v", "LosOS", "/d", &line, "/f"]);
        } else {
            asked.args(["delete", key, "/v", "LosOS", "/f"]);
        }
        // CREATE_NO_WINDOW: no console flashes up.
        asked.creation_flags(0x0800_0000).output()?;
        Ok(())
    }

    #[cfg(target_os = "macos")]
    fn entry(program: &str) -> String {
        let plain = program
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        include_str!("login/agent.plist").replace("PROGRAM", &plain)
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    fn entry(program: &str) -> String {
        // The desktop entry's own rules: quoted, and its reserved letters
        // escaped once for the string and once for the quotes.
        let mut quoted = String::new();
        for letter in program.chars() {
            match letter {
                '\\' => quoted.push_str(r"\\\\"),
                '"' | '`' | '$' => quoted.extend(['\\', '\\', letter]),
                '%' => quoted.push_str("%%"),
                other => quoted.push(other),
            }
        }
        include_str!("login/autostart.desktop").replace("PROGRAM", &quoted)
    }
}

#[cfg(test)]
mod tests;
