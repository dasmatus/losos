//! The `losos` command on this computer, for the `LosOS` app: found, or
//! downloaded from the latest release into `~/.local/bin`, where git's
//! credential helper and the AI tools keep finding it.

use std::ffi::{OsStr, OsString};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use super::running::Running;
use crate::problem::{Problem, Result};
use crate::self_update::install::{Agent, Download, Install};
use crate::self_update::release::Release;
use crate::tr;

/// A `losos` that knows `losos auth`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    path: PathBuf,
}

impl Program {
    /// Whether releases carry a `losos` for this kind of computer.
    #[must_use]
    pub fn published(os: &str, arch: &str) -> bool {
        (os, arch) == ("linux", "x86_64")
    }

    /// Where a download goes.
    #[must_use]
    pub fn home(home: &Path) -> PathBuf {
        home.join(".local/bin/losos")
    }

    /// The first `losos` in `search` (a `PATH`) or under `home` that is new
    /// enough.
    #[must_use]
    pub fn find(home: &Path, search: &OsStr) -> Option<Program> {
        std::env::split_paths(search)
            .filter(|dir| dir.is_absolute())
            .map(|dir| dir.join("losos"))
            .chain(std::iter::once(Program::home(home)))
            .map(|path| Program { path })
            .find(Program::new_enough)
    }

    /// Download the latest release's `losos` for `os` and `arch`, check it
    /// against its published SHA-256 and put it under `home`.
    ///
    /// # Errors
    /// When that fails, or the release predates `losos auth`.
    pub fn download(api_base: &str, home: &Path, os: &str, arch: &str) -> Result<Program> {
        let agent = Agent::agent();
        let release = Download::fetch_release(&agent, &Release::url(api_base, None), None)?;
        let assets = release.match_assets(os, arch)?;
        let expected =
            Release::parse_sha256(&Download::download_text(&agent, &assets.sha256_url)?)?;
        let bytes = Download::download_bytes(&agent, &assets.binary_url)?;
        Install::verify_sha256(&bytes, &expected)?;
        let path = Program::home(home);
        if path.exists() {
            Install::check_writable_install(&path)?;
        }
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|error| {
                Problem::new(
                    "losos::self_update::write",
                    format!("could not make {}: {error}", dir.display()),
                )
            })?;
        }
        Install::atomic_replace(&path, &bytes)?;
        let program = Program { path };
        if program.new_enough() {
            return Ok(program);
        }
        Err(Problem::new(
            "losos::app::too_old",
            tr!("tui.app.tooOld", version = &release.tag_name),
        ))
    }

    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Run `losos` with `args`, its answers read as events.
    ///
    /// # Errors
    /// When the program cannot be started.
    pub fn run(&self, args: &[&str]) -> Result<Running> {
        let mut command = self.command();
        command.arg("--json").args(args).envs(self.search());
        Program::patiently(|| Running::start(&mut command)).map_err(|error| {
            Problem::new(
                "losos::app::program",
                format!("could not run {}: {error}", self.path.display()),
            )
        })
    }

    /// `PATH` with the folder `losos` is in at its end. AI tools install into
    /// `~/.local/bin` too, which a desktop session's own `PATH` can lack.
    fn search(&self) -> Option<(&'static str, OsString)> {
        let own = self.path.parent()?.to_path_buf();
        let mut dirs: Vec<PathBuf> =
            std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect();
        if !dirs.contains(&own) {
            dirs.push(own);
        }
        Some(("PATH", std::env::join_paths(dirs).ok()?))
    }

    /// `losos` in the person's own environment: an `AppImage` points the
    /// app at the libraries it carries, which other programs must not load.
    fn command(&self) -> Command {
        let mut command = Command::new(&self.path);
        Program::own_environment(&mut command);
        command
    }

    /// Take what the app's `AppImage` set out of `command`'s environment.
    pub fn own_environment(command: &mut Command) {
        if std::env::var_os("APPIMAGE").is_none() {
            return;
        }
        for name in [
            "LD_LIBRARY_PATH",
            "LIBGL_DRIVERS_PATH",
            "LIBGL_ALWAYS_SOFTWARE",
            "__EGL_VENDOR_LIBRARY_FILENAMES",
            "__GLX_VENDOR_LIBRARY_NAME",
            "WEBKIT_DISABLE_DMABUF_RENDERER",
            "FONTCONFIG_FILE",
            "GDK_BACKEND",
            "GDK_PIXBUF_MODULE_FILE",
            "GIO_EXTRA_MODULES",
            "GIO_MODULE_DIR",
            "GSETTINGS_SCHEMA_DIR",
            "GTK_DATA_PREFIX",
            "GTK_EXE_PREFIX",
            "GTK_IM_MODULE_FILE",
            "GTK_PATH",
            "GTK_THEME",
        ] {
            command.env_remove(name);
        }
    }

    fn new_enough(&self) -> bool {
        self.path.is_file()
            && Program::patiently(|| {
                self.command()
                    .args(["auth", "--help"])
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
            })
            .is_ok_and(|status| status.success())
    }

    /// `start` again while the file is busy: a program another thread starts
    /// holds a fresh download open for a moment.
    fn patiently<T>(mut start: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> {
        for _ in 0..40 {
            match start() {
                Err(error) if error.kind() == ErrorKind::ExecutableFileBusy => {
                    std::thread::sleep(Duration::from_millis(25));
                }
                done => return done,
            }
        }
        start()
    }
}
