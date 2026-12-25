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

use crate::install_console::Console;
use crate::install_screen::{PlanSteps, Progress, Row};
use crate::installer::{plan_install, BlockDev, Options, Tang};
use crate::io_backend::{atomic_write, env_or};
use anyhow::{bail, Context};
use losos_install_core::{Keyfile, Lsblk, Machine, Note, Step};
use std::io::{Read, Write};
use std::net::ToSocketAddrs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Default upstream to install from. Overridable with `LOSOS_FLAKE_URL`.
pub const DEFAULT_FLAKE_URL: &str = "https://github.com/dasmatus/losos.git";
/// Where the flake is cloned to. Overridable with `LOSOS_FLAKE_WORK`.
pub const DEFAULT_FLAKE_WORK: &str = "/tmp/losos-flake";
/// The LUKS keyfile for the unattended path. Overridable with `LOSOS_KEYFILE`.
pub const DEFAULT_KEYFILE: &str = "/etc/keys/persist-keyfile";
/// Where the target file goes inside the clone.
pub const DEFAULT_TARGET_REL: &str = "modules/install-target.nix";
/// Where `--disko-script` writes the rendered target.
pub const DEFAULT_EMIT_FILE: &str = "/tmp/losos-install-target.nix";
/// How long to wait for the flake's host to resolve before giving up, in
/// seconds. Overridable with `LOSOS_NETWORK_TIMEOUT`.
const DEFAULT_NETWORK_TIMEOUT_SECS: u64 = 600;
/// Attempts at the clone itself once the host resolves.
const CLONE_ATTEMPTS: u32 = 3;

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
        let keys_arg = keys.map(|k| format!("--keys={k}"));
        let mut watch = Command::new("plymouth");
        watch.arg("watch-keystroke").args(&keys_arg);
        let mut child = watch
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .ok()?;
        let start = Instant::now();
        let mut ticked = None;
        let mut given_up = None;
        loop {
            if let Ok(Some(status)) = child.try_wait() {
                let mut key = String::new();
                if let Some(mut out) = child.stdout.take() {
                    let _ = out.read_to_string(&mut key);
                }
                return status.success().then_some(key);
            }
            let waited = start.elapsed();
            match (timeout, given_up) {
                (Some(t), None) if waited >= t => {
                    // Take the watch back rather than only killing the
                    // client: plymouthd would keep the trigger, and it
                    // would swallow a later key press. The client then
                    // exits by itself, or with the key if one beat this.
                    let _ = Command::new("plymouth")
                        .arg("ignore-keystroke")
                        .args(&keys_arg)
                        .status();
                    given_up = Some(Instant::now());
                }
                (Some(t), None) => {
                    let secs = waited.as_secs();
                    if ticked != Some(secs) {
                        ticked = Some(secs);
                        tick(t.saturating_sub(waited));
                    }
                }
                (_, Some(at)) if at.elapsed() > Duration::from_secs(2) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                _ => {}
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

/// Quote one argument for the shell used by util-linux `script`.
fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

/// Run a command in a pseudo-terminal and mirror its live output to tty2.
///
/// Keeping a PTY matters: disko and nixos-install must still see a terminal,
/// and any interactive prompt must still receive keyboard input. `script`
/// forwards the PTY to tty1 while recording the same stream on tty2. Outside
/// the installer ISO (where tty2 may not exist), use ordinary inherited stdio.
pub(crate) fn run_live(exe: &str, args: &[&str]) -> anyhow::Result<()> {
    let status =
        if std::env::var_os("LOSOS_INSTALLER_ISO").is_some() && Path::new("/dev/tty2").exists() {
            let command = std::iter::once(exe)
                .chain(args.iter().copied())
                .map(shell_quote)
                .collect::<Vec<_>>()
                .join(" ");
            // Two copies of the output: the live one on tty2, and one kept
            // in /run for a problem report (src/install_report.rs).
            let kept = crate::install_report::log_path();
            Command::new("script")
                .args(["-q", "-f", "-e", "-c", &command, "-O", "/dev/tty2", "-O"])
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
        let command = std::iter::once(exe)
            .chain(args.iter().copied())
            .collect::<Vec<_>>()
            .join(" ");
        bail!(
            "{command} failed ({status}); {}",
            crate::install_report::TTY2_HINT
        );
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
        bail!(
            "{exe} {} failed ({}):\n{}",
            args.join(" "),
            out.status,
            String::from_utf8_lossy(&out.stderr)
        );
    }
    Ok(())
}

impl Console {
    /// Write the box's name into the clone's overrides.
    pub(crate) fn name_box(work: &Path, name: &str) -> anyhow::Result<()> {
        let file = work.join(crate::autoprovision::MirrorPath::Overrides.as_str());
        let text = std::fs::read_to_string(&file)
            .with_context(|| format!("reading {}", file.display()))?;
        let named = crate::host_name::HostName(name.to_string()).write_into(&text);
        atomic_write(&file, named.as_bytes())
    }

    /// The mesh's staged configuration becomes this box's own.
    pub(crate) fn lay_provision(stage: &Path, work: &Path) -> anyhow::Result<()> {
        let src = stage.join(crate::autoprovision::StagePath::Overrides.as_str());
        let dst = work.join(crate::autoprovision::MirrorPath::Overrides.as_str());
        log_line(&format!(
            "autoprovision: {} becomes this box's own",
            crate::autoprovision::MirrorPath::Overrides.as_str()
        ));
        std::fs::copy(&src, &dst).with_context(|| {
            format!(
                "copying the staged configuration {} to {}",
                src.display(),
                dst.display()
            )
        })?;
        Ok(())
    }

    /// Push the box's record to the mirror, on a commit whose parent is the
    /// mirror's current head, so two machines provisioning at once refute
    /// each other by fast-forward rather than overwriting.
    ///
    /// Every way this can fail ends the function with a warning: the record
    /// it writes is bookkeeping for the mesh, and the running box repeats it
    /// every mesh sync push. The install it describes is already on the disk.
    pub(crate) fn register_provision(stage: &Path, work: &Path, mirror: &str, name: &str) {
        match register_box(stage, work, mirror, name) {
            Ok(()) => log_line(&format!(
                "autoprovision: {} is on the mirror under {}/",
                name,
                crate::autoprovision::MirrorPath::Boxes.as_str()
            )),
            Err(e) => log_line(&format!(
                "autoprovision: warning: the box did not register on the mirror ({e:#}); the running box's mesh sync shows it later"
            )),
        }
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
        let [.., url, work] = argv else {
            bail!("the clone has no URL and directory: {}", argv.join(" "));
        };
        let work = Path::new(work);
        let branch = argv
            .iter()
            .position(|a| a == "--branch")
            .and_then(|i| argv.get(i + 1));
        self.set_activity(Some("Checking network connection"));
        if let Some(host) = flake_host(url) {
            self.wait_for_network(&host)?;
        }
        self.set_activity(Some("Downloading repository"));
        let branch = branch.filter(|b| !channel_missing(url, b));
        let mut clone = vec!["clone", "--progress", "--depth", "1"];
        if let Some(b) = branch {
            clone.extend(["--branch", b.as_str()]);
        }
        let work_arg = work.to_string_lossy().into_owned();
        clone.extend([url.as_str(), work_arg.as_str()]);
        let mut attempt = 1;
        loop {
            if work.exists() {
                std::fs::remove_dir_all(work)
                    .with_context(|| format!("clearing {}", work.display()))?;
            }
            match run_live("git", &clone) {
                Ok(()) => break,
                Err(e) if attempt < CLONE_ATTEMPTS => {
                    log_line(&format!("losos-install: clone attempt {attempt} of {CLONE_ATTEMPTS} failed, retrying: {e:#}"));
                    std::thread::sleep(Duration::from_secs(5 * u64::from(attempt)));
                    attempt += 1;
                }
                Err(e) => return Err(e),
            }
        }
        self.set_activity(None);
        Ok(())
    }

    /// Wait for `host` to resolve, showing the wait on the splash.
    fn wait_for_network(&mut self, host: &str) -> anyhow::Result<()> {
        let secs = std::env::var("LOSOS_NETWORK_TIMEOUT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(DEFAULT_NETWORK_TIMEOUT_SECS);
        let waited = wait_for_host(host, Duration::from_secs(secs), |s| {
            self.set_network_wait(Some(s));
        });
        self.set_network_wait(None);
        waited
    }

    /// Move the splash's mark to plan step `step`, noting it for a problem
    /// report the first time.
    fn show_step(&mut self, step: usize, noted: &mut Option<usize>) {
        self.set_current(step);
        let Some((splash, p)) = self.screen.as_mut() else {
            return;
        };
        if *noted != Some(step) {
            *noted = Some(step);
            if let Some(s) = p.steps.get(step) {
                crate::install_report::note_step(s.doing, step + 1, p.steps.len());
            }
        }
        if p.current != step {
            p.current = step;
            splash.show_progress(p);
        }
    }
}

/// Build and push the registration commit (see
/// `Console::register_provision` above).
fn register_box(stage: &Path, work: &Path, mirror: &str, name: &str) -> anyhow::Result<()> {
    use crate::autoprovision::{MirrorPath, Record, StagePath};
    use crate::config_repo::Identity;

    let branch = MirrorPath::Branch.as_str();
    let record = Record { name };
    let (subject, body) = record.message();
    // A throwaway work tree: the clone of the flake dropped its .git on
    // purpose, and nothing of the installer repository may depend on this push.
    let scratch = stage.join("registration");
    let _ = std::fs::remove_dir_all(&scratch);
    std::fs::create_dir_all(&scratch).context("creating the registration scratch")?;

    let target_text = std::fs::read_to_string(work.join(MirrorPath::Target.as_str()))?;
    let overrides_text = std::fs::read_to_string(stage.join(StagePath::Overrides.as_str()))?;
    let [target_path, overrides_path] = record.paths();
    atomic_write(&scratch.join(&target_path), target_text.as_bytes())?;
    atomic_write(&scratch.join(&overrides_path), overrides_text.as_bytes())?;

    let index = scratch.join("index");
    let git = |args: &[&str], index_env: bool| git_in(&scratch, args, index_env.then_some(&index));
    git(&["init", "-q", "."], false)?;
    let (who, mail) = (Identity::CommitterName, Identity::CommitterEmail);
    git(&["config", "user.name", who.as_str()], false)?;
    git(&["config", "user.email", mail.as_str()], false)?;

    // The parent, when the mirror still has a branch: a fast-forward only.
    if git(
        &[
            "fetch",
            "-q",
            "--depth",
            "1",
            mirror,
            &format!("refs/heads/{branch}"),
        ],
        false,
    )
    .is_ok()
    {
        git(&["read-tree", "FETCH_HEAD"], true)?;
        git(
            &["update-index", "--add", &target_path, &overrides_path],
            true,
        )?;
    }

    let tree = git(&["write-tree"], true)?;
    let commit = if git(&["cat-file", "-e", "FETCH_HEAD^{commit}"], true).is_ok() {
        git(
            &[
                "commit-tree",
                &tree,
                "-p",
                "FETCH_HEAD",
                "-m",
                &subject,
                "-m",
                &body,
            ],
            true,
        )?
    } else {
        git(&["commit-tree", &tree, "-m", &subject, "-m", &body], true)?
    };
    git(
        &[
            "push",
            "-q",
            mirror,
            &format!("{commit}:refs/heads/{branch}"),
        ],
        false,
    )?;
    Ok(())
}

/// `git` in `dir`, with a scratch index when asked.
fn git_in(dir: &Path, args: &[&str], index: Option<&Path>) -> anyhow::Result<String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(dir).args(args);
    if let Some(index) = index {
        cmd.env("GIT_INDEX_FILE", index);
    }
    let out = cmd
        .stdin(Stdio::null())
        .output()
        .with_context(|| format!("running git {}", args.join(" ")))?;
    if !out.status.success() {
        bail!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Whether `url` answers and has no branch `branch`: a fork or a local copy
/// without the release channels, or the first hours before the first cut.
/// The installer then clones the default branch and the box's first nightly
/// update moves it to the channel. Anything else, an unreachable host
/// included, is left to the clone and its retries.
fn channel_missing(url: &str, branch: &str) -> bool {
    let missing = std::process::Command::new("git")
        .args(["ls-remote", "--exit-code", "--heads", url])
        .arg(format!("refs/heads/{branch}"))
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.code() == Some(2));
    if missing {
        log_line(&format!(
            "losos-install: {url} has no branch {branch}; cloning its default branch"
        ));
    }
    missing
}

/// The host a flake URL is fetched from, or `None` for a local path.
///
/// Covers the spellings `LOSOS_FLAKE_URL` realistically takes: `https://…`,
/// `git+https://…`, `ssh://user@host/…` and scp-style `user@host:path`.
fn flake_host(url: &str) -> Option<String> {
    let url = url.strip_prefix("git+").unwrap_or(url);
    let rest = match url.split_once("://") {
        Some(("file", _)) => return None,
        Some((_, rest)) => rest,
        // scp-style `git@host:owner/repo`; a bare path has no `:` before `/`.
        None => {
            let (head, _) = url.split_once(':')?;
            if head.contains('/') {
                return None;
            }
            head
        }
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    let host = authority.rsplit('@').next().unwrap_or(authority);
    let host = match host.rsplit_once(':') {
        Some((h, port)) if port.chars().all(|c| c.is_ascii_digit()) => h,
        _ => host,
    };
    (!host.is_empty()).then(|| host.to_string())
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
    let mut announced = false;
    loop {
        if (host, 443)
            .to_socket_addrs()
            .is_ok_and(|mut a| a.next().is_some())
        {
            if announced {
                log_line(&format!("losos-install: network is up, {host} resolves"));
            }
            return Ok(());
        }
        let waited = start.elapsed();
        if waited >= timeout {
            bail!(
                "no network: {host} did not resolve within {}s. Plug in a network \
                 cable, or run nmtui to join Wi-Fi, then run losos-install again",
                timeout.as_secs()
            );
        }
        if !announced || waited.as_secs() % 30 < 2 {
            log_line(&format!(
                "losos-install: waiting for network ({host} does not resolve yet, {}s so far). \
                 Plug in a cable; for Wi-Fi press Ctrl-C, run nmtui, then run losos-install",
                waited.as_secs()
            ));
            announced = true;
        }
        on_wait(waited.as_secs());
        std::thread::sleep(Duration::from_secs(2));
    }
}

/// Enumerate block devices with `lsblk --json --bytes`.
fn read_block_devices() -> anyhow::Result<Vec<BlockDev>> {
    let out = Command::new("lsblk")
        .args([
            "--json",
            "--bytes",
            "-o",
            "NAME,SIZE,RM,TYPE,MOUNTPOINTS,PKNAME",
        ])
        .output()
        .context("could not run lsblk")?;
    if !out.status.success() {
        bail!(
            "lsblk failed ({}): {}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let parsed = Lsblk::parse(&text).with_context(|| {
        format!(
            "could not parse lsblk output: {}",
            String::from_utf8_lossy(&out.stdout)
                .chars()
                .take(200)
                .collect::<String>()
        )
    })?;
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

/// The EFI variable that says whether the firmware enforced Secure Boot
/// when it started this medium's loader: four attribute bytes, then one
/// byte, 1 for enabled.
const SECURE_BOOT_VAR: &str =
    "/sys/firmware/efi/efivars/SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c";

/// What the firmware did about Secure Boot before this medium ran.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecureBoot {
    /// UEFI, `SecureBoot` = 1: the firmware verified the medium's loader
    /// against its `db` before starting it, so the kernel, initrd and
    /// command line now running are the ones that were signed.
    Enabled,
    /// UEFI, `SecureBoot` = 0 (or no variable): nothing was verified.
    Disabled,
    /// Legacy BIOS: the feature does not exist there.
    Bios,
}

impl SecureBoot {
    /// Decode the variable's contents as the kernel exposes them in efivarfs.
    #[must_use]
    pub fn from_efivar(bios: bool, var: Option<&[u8]>) -> Self {
        if bios {
            return SecureBoot::Bios;
        }
        match var {
            Some(bytes) if bytes.len() >= 5 && bytes[4] == 1 => SecureBoot::Enabled,
            _ => SecureBoot::Disabled,
        }
    }

    /// The line the installer prints above its firmware menu, so the person
    /// at the screen sees whether the medium they booted was verified.
    #[must_use]
    pub fn banner(self) -> &'static str {
        match self {
            SecureBoot::Enabled => {
                "Secure Boot: enabled. The firmware verified this medium's signature."
            }
            SecureBoot::Disabled => {
                "Secure Boot: disabled. The firmware did not check this medium's signature."
            }
            SecureBoot::Bios => "Secure Boot: not available (legacy BIOS boot).",
        }
    }
}

/// Read the firmware's Secure Boot state for this boot.
#[must_use]
pub fn secure_boot_state() -> SecureBoot {
    let var = std::fs::read(SECURE_BOOT_VAR).ok();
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
#[derive(Debug, Clone, Default)]
pub struct Flags {
    pub tpm: bool,
    pub tang: Vec<Tang>,
    pub bios: Option<bool>,
    pub drives: Option<Vec<String>>,
    pub no_install: bool,
    pub disko_script: Option<PathBuf>,
    pub emit_target: Option<PathBuf>,
    pub gpg_keys: Vec<String>,
}

impl Flags {
    /// Fill in the environment-overridable defaults around the parsed CLI flags.
    #[must_use]
    pub fn into_options(self) -> Options {
        use crate::autoprovision::MeshVar;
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
        Options {
            tpm,
            tang,
            firmware: if bios.unwrap_or_else(booted_in_bios) {
                crate::installer::Firmware::Bios
            } else {
                crate::installer::Firmware::Uefi
            },
            drives,
            no_install,
            disko_script,
            emit_target,
            flake_url: env_or("LOSOS_FLAKE_URL", DEFAULT_FLAKE_URL),
            // modules/installer.nix sets it to the channel the box will follow.
            flake_branch: std::env::var("LOSOS_FLAKE_BRANCH")
                .ok()
                .filter(|b| !b.trim().is_empty()),
            flake_work: PathBuf::from(env_or("LOSOS_FLAKE_WORK", DEFAULT_FLAKE_WORK)),
            keyfile: PathBuf::from(env_or("LOSOS_KEYFILE", DEFAULT_KEYFILE)),
            target_rel: PathBuf::from(DEFAULT_TARGET_REL),
            emit_file: PathBuf::from(DEFAULT_EMIT_FILE),
            gpg_keys,
            report_client_id: crate::install_report::client_id(),
            // The provision driver writes these three before the install half
            // takes over; a plain install sees them unset (the medium's mirror
            // variable alone changes nothing: a plan without a stage is an
            // ordinary install).
            provision_stage: MeshVar::Stage
                .value()
                .map(PathBuf::from)
                .filter(|p| !p.as_os_str().is_empty()),
            mirror: MeshVar::MirrorUrl
                .value()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty()),
            box_name: MeshVar::BoxName
                .value()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty()),
            official_edge: crate::install_edge::MediumEdge::url(),
            // Set by the CLI from --edgeless and --host-name (or drawn there).
            edgeless: false,
            host_name: String::new(),
        }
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
    let mut bytes = [0u8; 32];
    rand::fill(&mut bytes[..]);
    let secret: String = crate::io_backend::hex(&bytes);
    let digest = ring::digest::digest(&ring::digest::SHA256, secret.as_bytes());
    let hash: String = crate::io_backend::hex(digest.as_ref());
    let mut child = Command::new("curl")
        .args([
            "-sS",
            "--fail-with-body",
            "--connect-timeout",
            "10",
            "--max-time",
            "30",
            "--retry",
            "3",
            "-H",
            "Content-Type: application/json",
            "--data-binary",
            "@-",
        ])
        .arg(format!("{base}/tang/keys"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("running curl")?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(format!(r#"{{"claim":"{hash}"}}"#).as_bytes())?;
    }
    let out = child.wait_with_output().context("running curl")?;
    if !out.status.success() {
        bail!(
            "the edge at {base} gave no Tang key ({}): {}{}",
            out.status,
            String::from_utf8_lossy(&out.stdout).trim(),
            String::from_utf8_lossy(&out.stderr).trim()
        );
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
    f.write_all(
        serde_json::json!({ "url": tang.url, "claim": secret })
            .to_string()
            .as_bytes(),
    )?;
    log_line(&format!(
        "losos-install: the edge {base} made a Tang key for this box ({})",
        tang.thumbprint
    ));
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
        let text = std::fs::read_to_string(&file)
            .map_err(|e| format!("reading the GPG key {}: {e}", file.display()))?;
        if text.trim().is_empty() {
            continue;
        }
        if let Some(why) = crate::installer::GpgKey::fault(&text) {
            return Err(format!(
                "the GPG key {} cannot be seeded: {why}",
                file.display()
            ));
        }
        let ring = losos_access::Keyring::parse(&text)
            .map_err(|e| format!("the GPG key {} cannot be seeded: {e}", file.display()))?;
        for key in ring.keys() {
            println!(
                "losos-install: seeding GPG key {} ({}) for terminal access",
                key.fingerprint,
                key.user_ids.first().map_or("no user id", String::as_str)
            );
        }
        keys.push(text.trim().to_string());
    }
    Ok(keys)
}

/// The provision half's preflight: read the mesh's shared configuration off
/// the mirror and stage it. Nothing here touches a disk, so a mirror that
/// yields nothing stops a provision before the installer plans any work.
///
/// The staged `overrides.nix` must pass the same shape gate an Apply does
/// (`crate::overrides::Overrides::check_apply`); the option-document and edge gates
/// run on the running box, before a take from the mirror ever lands.
///
/// The text must carry a signature ([`crate::mesh_sign::Seal`]) by one of
/// `trusted` (`--mesh-key`, or the medium's `LOSOS_MESH_TRUSTED_KEYS`), and
/// list that key in its own `losos.autoprovision.trustedKeys`, so the box it
/// installs goes on taking that box's word. An unsigned mirror, on any
/// transport, provisions nothing.
///
/// Returns the stage root, the directory the install plan lays from.
///
/// # Errors
/// The mirror cannot be read, is unsigned or is signed by no trusted key.
pub fn stage_provision(
    mirror: &str,
    name: &str,
    stage: &Path,
    trusted: &[String],
) -> anyhow::Result<PathBuf> {
    use crate::autoprovision::{MirrorPath, RemoteHeads};

    let (branch, overrides) = (MirrorPath::Branch.as_str(), MirrorPath::Overrides.as_str());
    let _ = std::fs::remove_dir_all(stage);
    std::fs::create_dir_all(stage).with_context(|| format!("creating {}", stage.display()))?;

    log_line(&format!(
        "autoprovision: reading the mesh's configuration from {mirror}"
    ));
    let out = Command::new("git")
        .args(["ls-remote", "-q", "--heads", mirror])
        .stdin(Stdio::null())
        .output()
        .context("running git ls-remote (is git on the installer's PATH?)")?;
    if !out.status.success() {
        bail!(
            "the mesh mirror {mirror} could not be reached ({}): losos-install cannot learn what the mesh runs",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    let heads = RemoteHeads::parse(&String::from_utf8_lossy(&out.stdout));
    if !heads.contains_key(branch) {
        bail!(
            "the mirror {mirror} has no branch {branch}: nothing to provision from. It is made by the first mesh box's sync (losos.autoprovision.enable), or `losos-ctl install` installs a stock box"
        );
    }
    let scratch = stage.join("mirror.git");
    std::fs::create_dir_all(&scratch).context("creating the mirror scratch")?;
    git_in(&scratch, &["init", "-q", "."], None)?;
    git_in(
        &scratch,
        &[
            "fetch",
            "-q",
            "--depth",
            "1",
            "--no-tags",
            mirror,
            &format!("refs/heads/{branch}"),
        ],
        None,
    )?;
    let Ok(text) = git_in(
        &scratch,
        &["show", &format!("FETCH_HEAD:{overrides}")],
        None,
    ) else {
        bail!(
            "the mirror's {branch} has no {overrides}: the mesh's shared configuration is missing - let a box's mesh sync seed it"
        );
    };
    if trusted.is_empty() {
        bail!(
            "no mesh key to check the mirror's signature with: pass --mesh-key ed25519:<key> (the `key` of a mesh box's GET /api/config mesh), or build the medium with LOSOS_MESH_KEYS"
        );
    }
    let seal = git_in(
        &scratch,
        &[
            "show",
            &format!("FETCH_HEAD:{}", crate::mesh_sign::Seal::path()),
        ],
        None,
    )
    .ok();
    let signed =
        crate::mesh_sign::Seal::verify(seal.as_deref(), &text, trusted).map_err(|fault| {
            anyhow::anyhow!("the mesh's shared configuration was not provisioned: {fault}")
        })?;
    let set = crate::overrides::Overrides(&text).assignments();
    let listed = set.iter().any(|(k, v)| {
        k == "autoprovision.trustedKeys" && v.contains(&format!("\"{}\"", signed.key))
    });
    if !listed {
        bail!(
            "the mesh's configuration is signed by {} with {}, which its own losos.autoprovision.trustedKeys does not list: the box would refuse every later change from it. Add the key on that box and provision again",
            signed.box_name,
            signed.key
        );
    }
    log_line(&format!(
        "autoprovision: the mesh's configuration is signed by {} ({})",
        signed.box_name, signed.key
    ));
    if let Err(why) = crate::overrides::Overrides(&text).check_apply() {
        bail!(
            "the mesh's shared configuration does not pass the Apply gate ({why}); fix it in a mesh box clone, push, and provision again"
        );
    }
    atomic_write(
        &stage.join(crate::autoprovision::StagePath::Overrides.as_str()),
        text.as_bytes(),
    )?;
    let info = serde_json::json!({ "name": name, "mirror": mirror });
    atomic_write(
        &stage.join(crate::autoprovision::StagePath::Info.as_str()),
        info.to_string().as_bytes(),
    )?;
    Ok(stage.to_path_buf())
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
    let devs = match opts.drives {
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
    crate::install_watch::Watch::set_plan(&steps, drives.clone(), opts.tpm);
    crate::install_watch::Watch::update_progress(0, Some("Preparing installer".into()), None);
    let screen = splash.filter(|_| opts.emit_target.is_none()).map(|splash| {
        let progress = Progress {
            steps,
            current: 0,
            drives,
            tpm: opts.tpm,
            network_wait: None,
            activity: Some("Preparing installer".into()),
        };
        splash.show_progress(&progress);
        (splash, progress)
    });
    let mut machine = Machine {
        runner: Console {
            opts: opts.clone(),
            screen,
            current: 0,
            activity: Some("Preparing installer".into()),
            network_wait: None,
        },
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
