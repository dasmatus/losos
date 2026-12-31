//! The installer medium's side of `losos-ctl install`: the splash, the
//! console's commands, the network wait before the clone, and the entry
//! point that walks losos-install-core's plan through [`Console`].
//!
//! Every external command is invoked with an argument list, never a shell
//! string, so there is no quoting to get wrong on a path that formats disks.
//!
//! Long-running commands (`disko`, `nixos-install`, a prebuilt disko script)
//! run in a pseudo-terminal whose live output is mirrored to tty2. That keeps
//! terminal-sensitive output and prompts working on tty1 while tty2 remains a
//! readable command log. Outside the installer ISO, stdio is inherited normally.

mod shown;

use crate::install_console::Console;
use crate::install_screen::{PlanSteps, Progress, Row};
use crate::installer::{plan_install, BlockDev, Options, Tang};
use crate::io_backend::{atomic_write, env_or};
use anyhow::Context;
use losos_install_core::{Keyfile, Lsblk, Machine, Note, Step};
use losos_installer_core::clone::{BranchProbe, CloneJob, FlakeUrl, NetworkWait};
use losos_installer_core::command_line::CommandLine;
use losos_installer_core::drive_list::DriveList;
use losos_installer_core::edge_request::EdgeRequest;
use losos_installer_core::gpg_file::GpgFile;
use losos_installer_core::keystroke::{KeyWait, WaitStep};
use losos_installer_core::medium::{MediumDefault, Setting};
use losos_installer_core::mesh::MeshNote;
use losos_installer_core::secure_boot::SecureBoot;
use std::io::{Read, Write};
use std::net::ToSocketAddrs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The installer medium's boot screen, when it is the one on tty1.
///
/// modules/installer.nix sets `LOSOS_SPLASH` when Plymouth is drawing in
/// graphics on tty1. The panel under the logo is then the installer's
/// screen (losos-installer-core's `screen` says what it shows). Plymouth reads the
/// keyboard while it draws, so keys come from `plymouth watch-keystroke`,
/// never from stdin. tty1's text still gets everything the install prints,
/// underneath the picture, and is what shows once the splash is gone.
#[derive(Debug, Clone, Copy)]
pub struct Splash;

impl Splash {
    #[must_use]
    pub fn detect() -> Option<Splash> {
        std::env::var_os("LOSOS_SPLASH").map(|_| Splash)
    }

    /// Put `rows` on the panel. A screen that fails to draw never stops the
    /// install: the same news is in tty1's text.
    pub fn show(self, rows: &[Row]) {
        for msg in Row::messages(rows) {
            let _ = Command::new("plymouth")
                .arg("update")
                .arg(format!("--status={msg}"))
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }

    /// Wait for one of `keys` (any key, Enter included, for `None`), for at
    /// most `timeout`, calling `tick` with the time left about once a
    /// second. `None` on a timeout, or when Plymouth is gone.
    pub fn key(
        self,
        keys: Option<&str>,
        timeout: Option<Duration>,
        mut tick: impl FnMut(Duration),
    ) -> Option<String> {
        let keys_arg = KeyWait::keys_arg(keys);
        let mut watch = Command::new("plymouth");
        watch.arg("watch-keystroke").args(&keys_arg);
        let mut child = watch
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let start = Instant::now();
        let mut wait = KeyWait::new(timeout);
        loop {
            if let Ok(Some(status)) = child.try_wait() {
                let mut key = String::new();
                if let Some(mut out) = child.stdout.take() {
                    let _ = out.read_to_string(&mut key);
                }
                return status.success().then_some(key);
            }
            match wait.next(start.elapsed()) {
                WaitStep::Look => {}
                WaitStep::Tick(left) => tick(left),
                WaitStep::TakeBack => {
                    let _ = Command::new("plymouth")
                        .arg("ignore-keystroke")
                        .args(&keys_arg)
                        .status();
                    wait.taken_back(start.elapsed());
                }
                WaitStep::End => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

/// Write an installer message to tty1 and, on the installer ISO, tty2.
pub fn log_line(message: &str) {
    println!("{message}");
    crate::install_watch::Watch::push_log(message);
    if std::env::var_os("LOSOS_INSTALLER_ISO").is_some() {
        crate::install_report::keep_line(message);
    }
    // Always attempt tty2 on the installer ISO, independent of the PTY setup.
    if std::env::var_os("LOSOS_INSTALLER_ISO").is_some() || Path::new("/dev/tty2").exists() {
        if let Ok(mut tty) = std::fs::OpenOptions::new().write(true).open("/dev/tty2") {
            let _ = writeln!(tty, "{message}");
        }
    }
}

/// Run a command in a pseudo-terminal and mirror its live output to tty2.
///
/// Keeping a PTY matters: disko and nixos-install must still see a terminal,
/// and any interactive prompt must still receive keyboard input. `script`
/// forwards the PTY to tty1 while recording the same stream on tty2. Outside
/// the installer ISO (where tty2 may not exist), use ordinary inherited stdio.
pub(crate) fn run_live(exe: &str, args: &[&str]) -> anyhow::Result<()> {
    let line = CommandLine::new(exe, args);
    let status =
        if std::env::var_os("LOSOS_INSTALLER_ISO").is_some() && Path::new("/dev/tty2").exists() {
            // Two copies of the output: the live one on tty2, and one kept
            // in /run for a problem report (src/install_report.rs).
            let kept = crate::install_report::log_path();
            Command::new("script")
                .args([
                    "-q",
                    "-f",
                    "-e",
                    "-c",
                    &line.quoted(),
                    "-O",
                    "/dev/tty2",
                    "-O",
                ])
                .arg(&kept)
                .status()
                .with_context(|| format!("could not start {exe} through script"))?
        } else {
            Command::new(exe)
                .args(args)
                .status()
                .with_context(|| format!("could not start {exe}"))?
        };
    if !status.success() {
        let hint = losos_installer_core::report::Stop::tty2_hint();
        return Err(anyhow::Error::msg(line.failed_live(status, hint)));
    }
    Ok(())
}

/// Run a command quietly, surfacing stderr only if it fails.
pub(crate) fn run_quiet(exe: &str, args: &[&str]) -> anyhow::Result<()> {
    let out = Command::new(exe)
        .args(args)
        .output()
        .with_context(|| format!("could not start {exe}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let line = CommandLine::new(exe, args);
        return Err(anyhow::Error::msg(line.failed_quiet(out.status, &stderr)));
    }
    Ok(())
}

impl Console {
    /// Write the box's name into the clone's overrides.
    pub(crate) fn name_box(work: &Path, name: &str) -> anyhow::Result<()> {
        let file = work.join(crate::autoprovision::MeshPath::Overrides.as_str());
        let text = std::fs::read_to_string(&file)
            .with_context(|| format!("reading {}", file.display()))?;
        let named = crate::host_name::HostName::new(name.to_string()).write_into(&text);
        atomic_write(&file, named.as_bytes())
    }

    /// The staged settings become this box's own.
    pub(crate) fn lay_provision(stage: &Path, work: &Path) -> anyhow::Result<()> {
        let src = stage.join(crate::autoprovision::StagePath::Overrides.as_str());
        let dst = work.join(crate::autoprovision::MeshPath::Overrides.as_str());
        let laid = MeshNote::Laid(crate::autoprovision::MeshPath::Overrides.as_str());
        log_line(&laid.to_string());
        std::fs::copy(&src, &dst).with_context(|| {
            format!(
                "copying the staged configuration {} to {}",
                src.display(),
                dst.display()
            )
        })?;
        Ok(())
    }

    /// Clone the flake: `argv` is the plan's `git clone [--branch B] URL
    /// WORK`, run with git's progress.
    ///
    /// The autorun ISO starts this from tty1's autologin, which getty reaches
    /// long before `NetworkManager` has a DHCP lease, so the first clone used to
    /// die with "Could not resolve host" and drop the owner to a root shell.
    /// It now waits for the flake's host to resolve, then retries the clone a
    /// couple of times for a flaky first connection; nothing destructive has
    /// run yet. A channel the remote lacks falls back to its default branch.
    pub(crate) fn clone_flake(&mut self, argv: &[String]) -> anyhow::Result<()> {
        let mut job = CloneJob::parse(argv).map_err(anyhow::Error::msg)?;
        let work = Path::new(job.work());
        self.set_activity(Some("Checking network connection"));
        if let Some(host) = FlakeUrl::new(job.url()).host() {
            self.wait_for_network(&host)?;
        }
        self.set_activity(Some("Downloading repository"));
        job.set_branch(
            job.branch()
                .filter(|name| !channel_missing(job.url(), name)),
        );
        let clone = job.args();
        let mut attempt = 1;
        loop {
            if work.exists() {
                std::fs::remove_dir_all(work)
                    .with_context(|| format!("clearing {}", work.display()))?;
            }
            match run_live("git", &clone) {
                Ok(()) => break,
                Err(e) => {
                    let Some((line, pause)) = CloneJob::retry(attempt, &format!("{e:#}")) else {
                        return Err(e);
                    };
                    log_line(&line);
                    std::thread::sleep(pause);
                    attempt += 1;
                }
            }
        }
        self.set_activity(None);
        Ok(())
    }

    /// Wait for `host` to resolve, showing the wait on the splash.
    fn wait_for_network(&mut self, host: &str) -> anyhow::Result<()> {
        let limit = std::env::var("LOSOS_NETWORK_TIMEOUT").ok();
        let waited = wait_for_host(host, NetworkWait::limit(limit.as_deref()), |s| {
            self.set_network_wait(Some(s));
        });
        self.set_network_wait(None);
        waited
    }
}

/// Whether `url` answers and has no branch `branch` ([`BranchProbe`]).
fn channel_missing(url: &str, branch: &str) -> bool {
    let probe = BranchProbe::new(url, branch);
    let missing = Command::new("git")
        .args(probe.args())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| BranchProbe::missing(status.code()));
    if missing {
        log_line(&probe.note());
    }
    missing
}

/// Block until `host` resolves, printing progress, or fail after `timeout`.
///
/// Resolution is the test because it is what the clone failed on, and it
/// needs a lease and a working resolver: exactly what is missing while
/// `NetworkManager` is still coming up. Ctrl-C ends the wait (the login
/// wrapper then drops to a shell), which is how the owner gets to `nmtui` to
/// join Wi-Fi before running `losos-install` again. Under the splash
/// `on_wait` gets the seconds waited so far, every two seconds of the wait.
fn wait_for_host(
    host: &str,
    timeout: Duration,
    mut on_wait: impl FnMut(u64),
) -> anyhow::Result<()> {
    let start = Instant::now();
    let mut wait = NetworkWait::new(host, timeout);
    loop {
        if (host, 443)
            .to_socket_addrs()
            .is_ok_and(|mut a| a.next().is_some())
        {
            if let Some(line) = wait.resolved() {
                log_line(&line);
            }
            return Ok(());
        }
        let waited = start.elapsed();
        if let Some(line) = wait.unresolved(waited).map_err(anyhow::Error::msg)? {
            log_line(&line);
        }
        on_wait(waited.as_secs());
        std::thread::sleep(Duration::from_secs(2));
    }
}

/// Enumerate block devices with `lsblk --json --bytes`.
pub(crate) fn read_block_devices() -> anyhow::Result<Vec<BlockDev>> {
    let out = Command::new("lsblk")
        .args(DriveList::args())
        .output()
        .context("could not run lsblk")?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(anyhow::Error::msg(DriveList::failed(out.status, &stderr)));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let parsed = Lsblk::parse(&text).with_context(|| DriveList::unreadable(&text))?;
    Ok(parsed.blockdevices)
}

/// Whether the installer medium itself was booted in legacy BIOS mode.
///
/// The kernel only creates `/sys/firmware/efi` when the firmware handed it EFI
/// tables, so its absence is the standard test. The installed system has to
/// boot the way the machine did, because that is the only firmware proven to
/// work on it.
#[must_use]
pub fn booted_in_bios() -> bool {
    !Path::new("/sys/firmware/efi").exists()
}

/// Read the firmware's Secure Boot state for this boot.
#[must_use]
pub fn secure_boot_state() -> SecureBoot {
    let var = std::fs::read(SecureBoot::variable()).ok();
    SecureBoot::from_efivar(booted_in_bios(), var.as_deref())
}

/// Whether the installer medium can see a TPM2 chip.
///
/// `/dev/tpmrm0` is the kernel's resource-managed interface, which is what
/// systemd-cryptenroll and the initrd's systemd-cryptsetup open; `/dev/tpm0`
/// is the raw one, present whenever the driver bound at all. Either means the
/// hardware is there; the enrolment itself is what proves the chip works, and
/// it runs before anything slow.
#[must_use]
pub fn tpm_present() -> bool {
    Path::new("/dev/tpmrm0").exists() || Path::new("/dev/tpm0").exists()
}

/// The installer's parsed CLI flags, before [`Flags::into_options`] fills in
/// the environment-overridable defaults around them.
#[derive(Debug, Clone, Default, losos_fields::Fields)]
#[fields(build)]
pub struct Flags {
    tpm: bool,
    tang: Vec<Tang>,
    bios: Option<bool>,
    drives: Option<Vec<String>>,
    no_install: bool,
    disko_script: Option<PathBuf>,
    emit_target: Option<PathBuf>,
    gpg_keys: Vec<String>,
}

impl Flags {
    /// Fill in the environment-overridable defaults around the parsed CLI flags.
    #[must_use]
    pub fn into_options(self) -> Options {
        use crate::autoprovision::{Mesh, MeshVar};
        let Flags {
            tpm,
            tang,
            bios,
            drives,
            no_install,
            disko_script,
            emit_target,
            gpg_keys,
        } = self;
        let stage = MeshVar::Stage.value().filter(|path| !path.is_empty());
        let stage = stage.map(PathBuf::from);
        Options::build()
            .tpm(tpm)
            .tang(tang)
            .firmware(if bios.unwrap_or_else(booted_in_bios) {
                crate::installer::Firmware::Bios
            } else {
                crate::installer::Firmware::Uefi
            })
            .drives(drives)
            .no_install(no_install)
            .disko_script(disko_script)
            .emit_target(emit_target)
            .flake_url(env_or("LOSOS_FLAKE_URL", MediumDefault::FlakeUrl.as_str()))
            // modules/installer.nix sets it to the channel the box will follow.
            .flake_branch(Setting::verbatim(std::env::var("LOSOS_FLAKE_BRANCH").ok()))
            .flake_work(env_or("LOSOS_FLAKE_WORK", MediumDefault::FlakeWork.as_str()).into())
            .keyfile(env_or("LOSOS_KEYFILE", MediumDefault::Keyfile.as_str()).into())
            .target_rel(PathBuf::from(MediumDefault::TargetRel.as_str()))
            .emit_file(PathBuf::from(MediumDefault::EmitFile.as_str()))
            .gpg_keys(gpg_keys)
            .report_client_id(crate::install_report::client_id())
            // Set by the provision driver alone; a plain install has neither.
            .mesh_keys(match stage {
                Some(_) => Mesh::keys_from(MeshVar::TrustedKeys.value().as_deref()),
                None => Vec::new(),
            })
            .provision_stage(stage)
            .official_edge(crate::install_edge::MediumEdge::url())
            // Set by the CLI from --edgeless and --host-name (or drawn there).
            .edgeless(false)
            .host_name(String::new())
            .done()
    }
}

/// Ask the edge at `base` for a Tang key of this box's own
/// (`--tang-edge`, edge/registrar/src/tang.rs). The secret that later names
/// the box's owner to the edge is made here and written with the key's
/// address to `claim` (0600, `{"url", "claim"}`); the edge keeps only its
/// SHA-256. Runs before anything is planned, so an
/// edge that does not answer stops the install before any disk is touched.
///
/// # Errors
/// The edge did not answer, or the claim could not be written.
pub fn request_edge_tang(base: &str, claim: &Path) -> anyhow::Result<Tang> {
    use std::os::unix::fs::OpenOptionsExt;
    let base = crate::installer::EdgeKey::address(base).map_err(anyhow::Error::msg)?;
    let request = EdgeRequest::new(&base);
    let mut bytes = [0u8; 32];
    rand::fill(&mut bytes[..]);
    let secret: String = crate::io_backend::hex(&bytes);
    let digest = ring::digest::digest(&ring::digest::SHA256, secret.as_bytes());
    let hash: String = crate::io_backend::hex(digest.as_ref());
    let mut child = Command::new("curl")
        .args(EdgeRequest::curl_args())
        .arg(request.url())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("running curl")?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(EdgeRequest::body(&hash).as_bytes())?;
    }
    let out = child.wait_with_output().context("running curl")?;
    if !out.status.success() {
        let (stdout, stderr) = (
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr),
        );
        return Err(anyhow::Error::msg(
            request.refused(out.status, &stdout, &stderr),
        ));
    }
    let tang = crate::installer::edge_tang(&base, &String::from_utf8_lossy(&out.stdout))
        .map_err(anyhow::Error::msg)?;
    if let Some(dir) = claim.parent() {
        Keyfile::private_dir(dir).map_err(|e| anyhow::anyhow!(e.to_string()))?;
    }
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(claim)
        .with_context(|| format!("creating {}", claim.display()))?;
    f.write_all(EdgeRequest::claim(&tang.url, &secret).as_bytes())?;
    log_line(&request.made(&tang.thumbprint));
    Ok(tang)
}

/// The GPG keys to seed: every `--gpg-key FILE`, then the medium's own
/// (`$LOSOS_INSTALL_GPG_KEYS_FILE`, written from the ISO's
/// `losos.access.gpgKeys` by modules/installer.nix). Each file must hold
/// armoured public keys that parse and could be answered; one that does not
/// stops the install before any disk is touched, because a box seeded with
/// a key that never works has no other way to get one.
///
/// # Errors
/// A file cannot be read or holds no usable key.
pub fn load_gpg_keys(files: &[PathBuf]) -> Result<Vec<String>, String> {
    let mut all: Vec<PathBuf> = files.to_vec();
    if let Some(medium) = std::env::var_os("LOSOS_INSTALL_GPG_KEYS_FILE") {
        let medium = PathBuf::from(medium);
        if medium.exists() {
            all.push(medium);
        }
    }
    let mut keys = Vec::new();
    for file in all {
        let text = std::fs::read_to_string(&file);
        let file = GpgFile::new(file.display());
        let text = text.map_err(|e| file.unreadable(e))?;
        let Some(armored) = file.key(&text)? else {
            continue;
        };
        let ring = losos_access::Keyring::parse(&text).map_err(|e| file.refused(e))?;
        for key in ring.keys() {
            let user_id = key.user_ids().first().map(String::as_str);
            println!("{}", GpgFile::<&str>::seeding(key.fingerprint(), user_id));
        }
        keys.push(armored.to_string());
    }
    Ok(keys)
}

/// Plan and run an install.
///
/// Devices are only enumerated when auto-detecting, so `--drives` works on a
/// machine where `lsblk` would fail or is absent. Under the splash the
/// panel shows the plan's steps, moving its mark as each one starts.
///
/// # Errors
/// Planning or any step of the plan failed.
pub fn run_install(opts: &Options, splash: Option<Splash>) -> anyhow::Result<()> {
    let devs = match opts.drives() {
        Some(_) => Vec::new(),
        None => read_block_devices()?,
    };
    let plan = plan_install(opts, &devs).map_err(anyhow::Error::msg)?;
    let (steps, owner) = PlanSteps::of(&plan.0);
    let drives = plan
        .0
        .iter()
        .find_map(|s| match s {
            Step::Note(Note::Drives(d)) => Some(d.clone()),
            _ => None,
        })
        .unwrap_or_default();
    crate::install_watch::Watch::set_plan(&steps, drives.clone(), opts.tpm());
    crate::install_watch::Watch::update_progress(0, Some("Preparing installer".into()), None);
    let screen = splash
        .filter(|_| opts.emit_target().is_none())
        .map(|splash| {
            let progress = Progress::build()
                .steps(steps)
                .current(0)
                .drives(drives)
                .tpm(opts.tpm())
                .network_wait(None)
                .activity(Some("Preparing installer".into()))
                .done();
            splash.show_progress(&progress);
            (splash, progress)
        });
    let mut machine = Machine {
        runner: Console::build()
            .opts(opts.clone())
            .screen(screen)
            .current(0)
            .activity(Some("Preparing installer".into()))
            .network_wait(None)
            .done(),
        entropy: PathBuf::from("/dev/urandom"),
        committer: Options::committer(),
    };
    let mut noted = None;
    for (step, &at) in plan.0.iter().zip(&owner) {
        machine.runner.show_step(at, &mut noted);
        if let Step::EnsureKeyfile(path) = step {
            if !path.exists() {
                log_line(&format!("losos-install: generating {}", path.display()));
            }
        }
        step.run(&mut machine)
            .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    }
    rustix::fs::sync(); // "Done" means on the disk: the owner may pull the plug.
    Ok(())
}

#[cfg(test)]
mod tests;
