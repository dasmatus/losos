//! Download the admin UI's models while disko formats, and seed them into the
//! store before `nixos-install` runs: this half runs aria2c and `nix-store`,
//! `losos_installer_core::models` holds the urls and hashes. Nothing here may
//! fail an install: one that substitutes the UI never needs the files, and
//! one that builds it fetches them again.

use crate::installer_io;
use losos_installer_core::models::Model;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// Downloads in flight, started by [`Predownload::begin`].
pub struct Predownload {
    dir: PathBuf,
    running: Vec<(Model, Child)>,
}

impl Predownload {
    /// Start downloading every model beside the install. `None` when downloads
    /// are off (`LOSOS_SKIP_MODEL_PREDOWNLOAD`), when the scratch directory
    /// cannot be made, or when aria2c cannot start; each is only a warning.
    #[must_use]
    pub fn begin() -> Option<Self> {
        if std::env::var_os("LOSOS_SKIP_MODEL_PREDOWNLOAD").is_some() {
            return None;
        }
        let dir = std::env::temp_dir().join(format!("losos-models-{}", std::process::id()));
        std::fs::create_dir_all(&dir).ok()?;
        let dir_text = dir.to_string_lossy().into_owned();
        let mut running = Vec::new();
        for model in Model::all() {
            let args = model.aria2_args(&dir_text);
            let Some((exe, rest)) = args.split_first() else {
                continue;
            };
            match Command::new(exe)
                .args(rest)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            {
                Ok(child) => running.push((model, child)),
                Err(err) => {
                    installer_io::log_line(&format!(
                        "losos-install: model pre-download unavailable ({err}); continuing"
                    ));
                    for (_, mut child) in running {
                        let _ = child.kill();
                    }
                    return None;
                }
            }
        }
        installer_io::log_line(
            "losos-install: pre-downloading the admin UI models while the disks format",
        );
        Some(Self { dir, running })
    }

    /// Wait for the downloads, at most three minutes past the format step, then
    /// check each file and seed the store with the bytes that match.
    pub fn finish(started: Option<Self>) {
        let Some(mut models) = started else {
            return;
        };
        let deadline = Instant::now() + Duration::from_secs(180);
        for (model, child) in &mut models.running {
            Self::wait(child, deadline);
            Self::seed(*model, &models.dir);
        }
        let _ = std::fs::remove_dir_all(&models.dir);
    }

    /// Poll one download until it exits or `deadline` passes, then stop it.
    fn wait(child: &mut Child, deadline: Instant) {
        loop {
            match child.try_wait() {
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(250));
                }
                Ok(None) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return;
                }
                Ok(Some(_)) | Err(_) => return,
            }
        }
    }

    /// Seed one verified file into the store under its fixed-output path,
    /// so the derivation that fetches it finds the output already made.
    fn seed(model: Model, dir: &Path) {
        let file = dir.join(model.file());
        let text = file.to_string_lossy().into_owned();
        let sum = Self::output("sha256sum", &[&text]);
        if !sum.as_deref().is_some_and(|sum| model.seeded(sum)) {
            installer_io::log_line(&format!(
                "losos-install: {} was not pre-downloaded; continuing",
                model.file()
            ));
            return;
        }
        match Self::output("nix-store", &["--add-fixed", "sha256", &text]) {
            Some(path) => installer_io::log_line(&format!(
                "losos-install: seeded {} into the store ({})",
                model.file(),
                path.trim()
            )),
            None => installer_io::log_line(&format!(
                "losos-install: could not seed {} into the store; continuing",
                model.file()
            )),
        }
    }

    /// A program's stdout, when it ran and answered.
    fn output(program: &str, args: &[&str]) -> Option<String> {
        let out = Command::new(program).args(args).output().ok()?;
        if !out.status.success() {
            return None;
        }
        String::from_utf8(out.stdout).ok()
    }
}
