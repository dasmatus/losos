//! Download the admin UI's models while disko formats, and seed them
//! into the store before `nixos-install` runs. `losos-installer-core`'s
//! `models` holds the list, the urls and the hashes
//! (nix/admin-ui-assets.nix pins the same); this half runs aria2c and
//! `nix-store`.
//!
//! Nothing here may fail an install: a substituted install never needs
//! the files, and one that must build the UI fetches them again exactly
//! as it did before. The pre-download only turns that fetch — one
//! connection inside a fixed-output builder, after the format step's
//! dead time has passed — into a lookup of bytes already verified.

use crate::installer_io;
use losos_installer_core::models::{Model, MODELS};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// How long past the format step a still-running download may finish.
const TAIL: Duration = Duration::from_secs(180);

/// Downloads in flight, started by [`begin`].
pub struct Predownload {
    dir: PathBuf,
    running: Vec<(Model, Child)>,
}

/// Start downloading every model beside the install. `None` — nothing
/// for [`finish`] to do — when downloads are off
/// (`LOSOS_SKIP_MODEL_PREDOWNLOAD`), when the scratch directory cannot
/// be made, or when aria2c cannot start; each is only a warning.
#[must_use]
pub fn begin() -> Option<Predownload> {
    if std::env::var_os("LOSOS_SKIP_MODEL_PREDOWNLOAD").is_some() {
        return None;
    }
    let dir = std::env::temp_dir().join(format!("losos-models-{}", std::process::id()));
    std::fs::create_dir_all(&dir).ok()?;
    let dir_text = dir.to_string_lossy().into_owned();
    let mut running = Vec::new();
    for model in MODELS {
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
    Some(Predownload { dir, running })
}

/// Wait for the downloads [`begin`] started — bounded by [`TAIL`] past
/// the format step — verify each file, and seed the store with the
/// bytes that check out.
pub fn finish(predownload: Option<Predownload>) {
    let Some(mut pre) = predownload else {
        return;
    };
    let deadline = Instant::now() + TAIL;
    for (model, child) in &mut pre.running {
        wait(child, deadline);
        seed(model, &pre.dir);
    }
    let _ = std::fs::remove_dir_all(&pre.dir);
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
fn seed(model: &Model, dir: &Path) {
    let file = dir.join(model.file());
    let text = file.to_string_lossy().into_owned();
    let sum = output("sha256sum", &[&text]);
    if !sum.as_deref().is_some_and(|sum| model.seeded(sum)) {
        installer_io::log_line(&format!(
            "losos-install: {} was not pre-downloaded; continuing",
            model.file()
        ));
        return;
    }
    match output("nix-store", &["--add-fixed", "sha256", &text]) {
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
