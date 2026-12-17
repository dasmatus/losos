//! The real [`Install`] implementation, and the `losos-ctl install` entry point.
//!
//! Every external command is invoked with an argument list, never a shell
//! string, so there is no quoting to get wrong on a path that formats disks.
//!
//! Long-running commands (`disko`, `nixos-install`, a prebuilt disko script)
//! run in a pseudo-terminal whose live output is mirrored to tty2. That keeps
//! terminal-sensitive output and prompts working on tty1 while tty2 remains a
//! readable command log. Outside the installer ISO, stdio is inherited normally.

use crate::install_screen::{self, Progress, Row};
use crate::installer::{
    execute, plan_install, resolve_drives, BlockDev, Install, LsblkOutput, Options, Tang,
};
use crate::io_backend::{atomic_write, env_or};
use anyhow::{bail, Context};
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
/// Random bytes drawn for a generated keyfile. The file itself is their hex
/// spelling, so it is twice this long; see `keyfile_text`.
const KEYFILE_RANDOM_BYTES: usize = 2048;
/// How long to wait for the flake's host to resolve before giving up, in
/// seconds. Overridable with `LOSOS_NETWORK_TIMEOUT`.
const DEFAULT_NETWORK_TIMEOUT_SECS: u64 = 600;
/// Attempts at the clone itself once the host resolves.
const CLONE_ATTEMPTS: u32 = 3;

/// The production installer, and the boot screen it reports to when the
/// medium's splash hosts it.
#[derive(Default)]
pub struct IoInstall {
    screen: Option<(Splash, Progress)>,
}

impl IoInstall {
    fn set_activity(&mut self, activity: Option<&str>) {
        if let Some((splash, progress)) = self.screen.as_mut() {
            progress.activity = activity.map(str::to_owned);
            splash.show(&install_screen::progress(progress));
        }
    }

    fn run_with_activity(
        &mut self,
        activity: &str,
        exe: &str,
        args: &[&str],
    ) -> anyhow::Result<()> {
        self.set_activity(Some(activity));
        let result = run_live(exe, args);
        self.set_activity(None);
        result
    }
}

/// The installer medium's boot screen, when it is the one on tty1.
///
/// modules/installer.nix sets `LOSOS_SPLASH` when Plymouth is drawing in
/// graphics on tty1. The panel under the logo is then the installer's
/// screen (install_screen.rs says what it shows). Plymouth reads the
/// keyboard while it draws, so keys come from `plymouth watch-keystroke`,
/// never from stdin. tty1's text still gets everything the install prints,
/// underneath the picture, and is what shows once the splash is gone.
#[derive(Debug, Clone, Copy)]
pub struct Splash;

impl Splash {
    pub fn detect() -> Option<Splash> {
        std::env::var_os("LOSOS_SPLASH").map(|_| Splash)
    }

    /// Put `rows` on the panel. A screen that fails to draw never stops the
    /// install: the same news is in tty1's text.
    pub fn show(self, rows: &[Row]) {
        for msg in install_screen::messages(rows) {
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
                        tick(t - waited);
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
fn log_line(message: &str) {
    println!("{message}");
    if std::env::var_os("LOSOS_INSTALLER_ISO").is_some() {
        crate::install_report::keep_line(message);
    }
    // Always attempt tty2 on the installer ISO so the live log is not
    // dependent on the calling context or PTY setup.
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
fn run_live(exe: &str, args: &[&str]) -> anyhow::Result<()> {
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
fn run_quiet(exe: &str, args: &[&str]) -> anyhow::Result<()> {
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

/// Make a directory owner-only (0700).
fn owner_only_dir(p: &Path) -> anyhow::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(p)?;
    std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o700))?;
    Ok(())
}

/// The keyfile's contents for `random` bytes of entropy: their lowercase hex
/// spelling, no newline.
///
/// The same file is read twice by two different readers, and they must see
/// the same bytes. At boot, stage 1 feeds `/crypto_keyfile.bin` to cryptsetup
/// as is, and so do `systemd-cryptenroll --unlock-key-file` (the TPM path's
/// enrolment) and `cryptsetup resize`. At format time, disko's luks `passwordFile` becomes
/// `<(echo -n "$(cat file)")` (lib/types/luks.nix), and bash's command
/// substitution drops every NUL byte and any trailing newlines. With raw
/// `/dev/urandom` output the volume was therefore formatted with a key that
/// was *not* the file's contents (4096 random bytes lose about 16 NULs), and
/// the first boot of a fresh install sat at "Please enter passphrase for disk
/// persist" with no passphrase anyone could type. Hex is NUL-free and
/// newline-free, so it survives the substitution byte for byte;
/// `nix/tests/install.nix` asserts the generated file opens the volume.
fn keyfile_text(random: &[u8]) -> String {
    use std::fmt::Write;
    random
        .iter()
        .fold(String::with_capacity(random.len() * 2), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        })
}

/// Make a file owner-only (0600). It holds a LUKS key.
fn owner_only_file(p: &Path) -> anyhow::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o600))?;
    Ok(())
}

impl Install for IoInstall {
    fn write_file_atomic(&mut self, path: &Path, text: &str) -> anyhow::Result<()> {
        atomic_write(path, text.as_bytes())
    }

    fn name_box(&mut self, work: &Path, name: &str) -> anyhow::Result<()> {
        let file = work.join(crate::autoprovision::OVERRIDES_PATH);
        let text = std::fs::read_to_string(&file)
            .with_context(|| format!("reading {}", file.display()))?;
        let named = crate::host_name::HostName(name.to_string()).write_into(&text);
        atomic_write(&file, named.as_bytes())
    }

    fn lay_provision(&mut self, stage: &Path, work: &Path) -> anyhow::Result<()> {
        let src = stage.join(crate::autoprovision::STAGE_OVERRIDES_FILE);
        let dst = work.join(crate::autoprovision::OVERRIDES_PATH);
        self.set_activity(Some("Reading the mesh's configuration"));
        log_line(&format!(
            "autoprovision: {} becomes this box's own",
            crate::autoprovision::OVERRIDES_PATH
        ));
        std::fs::copy(&src, &dst).with_context(|| {
            format!(
                "copying the staged configuration {} to {}",
                src.display(),
                dst.display()
            )
        })?;
        self.set_activity(None);
        Ok(())
    }

    /// Push the box's record to the mirror, on a commit whose parent is the
    /// mirror's current head, so two machines provisioning at once refute
    /// each other by fast-forward rather than overwriting.
    ///
    /// Every way this can fail ends the function with a warning: the record
    /// it writes is bookkeeping for the mesh, and the running box repeats it
    /// every mesh sync push. The install it describes is already on the disk.
    fn register_provision(&mut self, stage: &Path, work: &Path, mirror: &str, name: &str) {
        self.set_activity(Some("Recording the box on the mirror"));
        let done = register_box(stage, work, mirror, name);
        self.set_activity(None);
        match done {
            Ok(()) => log_line(&format!(
                "autoprovision: {} is on the mirror under {}/",
                name,
                crate::autoprovision::BOXES_DIR
            )),
            Err(e) => log_line(&format!(
                "autoprovision: warning: the box did not register on the mirror ({e:#}); the running box's mesh sync shows it later"
            )),
        }
    }

    /// Generate the LUKS keyfile unless one already exists.
    fn ensure_keyfile(&mut self, path: &Path) -> anyhow::Result<()> {
        if path.exists() {
            return Ok(());
        }
        log_line(&format!("losos-install: generating {}", path.display()));
        if let Some(dir) = path.parent() {
            owner_only_dir(dir)?;
        }
        let mut buf = vec![0u8; KEYFILE_RANDOM_BYTES];
        {
            std::fs::File::open("/dev/urandom")?.read_exact(&mut buf)?;
        }
        std::fs::write(path, keyfile_text(&buf))?;
        owner_only_file(path)
    }

    fn run_disko_script(&mut self, path: &Path) -> anyhow::Result<()> {
        self.run_with_activity(
            "Partitioning and formatting disks",
            &path.to_string_lossy(),
            &[],
        )
    }

    /// Clone the flake, then drop the clone's `.git`.
    ///
    /// This is not tidiness. Nix's git fetcher exposes only *tracked* files to
    /// flake evaluation, and `install-target.nix` is written into the clone
    /// after this returns — with `.git` present it would be invisible to
    /// `disko --flake` and `nixos-install --flake`, the `builtins.pathExists`
    /// guard in flake.nix would read false, and the build would fall back to
    /// the default target drive and TPM mode. That means formatting the wrong
    /// disk. Without `.git` the work dir is a plain path flake and every file
    /// in it is visible.
    ///
    /// The autorun ISO starts this from tty1's autologin, which getty reaches
    /// long before NetworkManager has a DHCP lease, so the first clone used to
    /// die with "Could not resolve host" and drop the owner to a root shell.
    /// It now waits for the flake's host to resolve, then retries the clone a
    /// couple of times for a flaky first connection. Nothing destructive has
    /// run by this point, so waiting is always safe.
    fn clone_flake(&mut self, url: &str, branch: Option<&str>, work: &Path) -> anyhow::Result<()> {
        self.set_activity(Some("Checking network connection"));
        if let Some(host) = flake_host(url) {
            let secs = std::env::var("LOSOS_NETWORK_TIMEOUT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(DEFAULT_NETWORK_TIMEOUT_SECS);
            let screen = &mut self.screen;
            let waited = wait_for_host(&host, Duration::from_secs(secs), |s| {
                if let Some((splash, p)) = screen.as_mut() {
                    p.network_wait = Some(s);
                    splash.show(&install_screen::progress(p));
                }
            });
            if let Some((splash, p)) = self.screen.as_mut() {
                if p.network_wait.take().is_some() && waited.is_ok() {
                    splash.show(&install_screen::progress(p));
                }
            }
            waited?;
        }
        self.set_activity(Some("Downloading repository"));
        let branch = branch.filter(|b| !channel_missing(url, b));
        let mut args = vec!["clone", "--progress", "--depth", "1"];
        if let Some(b) = branch {
            args.extend(["--branch", b]);
        }
        let work_arg = work.to_string_lossy().into_owned();
        args.extend([url, work_arg.as_str()]);
        let mut attempt = 1;
        loop {
            if work.exists() {
                std::fs::remove_dir_all(work)
                    .with_context(|| format!("clearing {}", work.display()))?;
            }
            match run_live("git", &args) {
                Ok(()) => break,
                Err(e) if attempt < CLONE_ATTEMPTS => {
                    log_line(&format!("losos-install: clone attempt {attempt} of {CLONE_ATTEMPTS} failed, retrying: {e:#}"));
                    std::thread::sleep(Duration::from_secs(5 * u64::from(attempt)));
                    attempt += 1;
                }
                Err(e) => return Err(e),
            }
        }
        self.set_activity(Some("Preparing downloaded repository"));
        let git_dir = work.join(".git");
        if git_dir.exists() {
            std::fs::remove_dir_all(&git_dir)
                .with_context(|| format!("removing {}", git_dir.display()))?;
        }
        self.set_activity(None);
        Ok(())
    }

    /// Format and mount.
    ///
    /// `--yes-wipe-all-disks` is required: disko's combined destroy mode
    /// otherwise prompts for confirmation on stdin, and an unattended run reads
    /// EOF and aborts. This *is* the destructive unattended installer, so the
    /// confirmation is answered up front.
    fn run_disko(&mut self, work: &Path) -> anyhow::Result<()> {
        let flake = format!("{}#install", work.to_string_lossy());
        self.run_with_activity(
            "Partitioning, encrypting and mounting disks",
            "disko",
            &[
                "--mode",
                "destroy,format,mount",
                "--yes-wipe-all-disks",
                "--flake",
                &flake,
            ],
        )
    }

    /// Bind `src` (under the mounted `/mnt/persist`) onto `dst` (under the
    /// `/mnt` tmpfs), creating both first.
    fn bind_mount(&mut self, src: &Path, dst: &Path) -> anyhow::Result<()> {
        std::fs::create_dir_all(src)?;
        std::fs::create_dir_all(dst)?;
        run_quiet(
            "mount",
            &["--bind", &src.to_string_lossy(), &dst.to_string_lossy()],
        )
    }

    fn run_nixos_install(&mut self, work: &Path) -> anyhow::Result<()> {
        let flake = format!("{}#install", work.to_string_lossy());
        // The GHCR cache proxy serves signed on-demand artifacts. Pass it
        // explicitly so nixos-install uses it even when the invocation
        // overrides options; the Pages fallback was removed because it is
        // unreliable.
        // The running medium's modules/cache.nix sets the same list; pass it
        // explicitly so a nix.conf override on the target cannot skip the proxy.
        let substituters = "http://127.0.0.1:8787";
        log_line("losos-install: starting nixos-install");
        log_line(&format!(
            "losos-install: substituters {substituters} (GHCR cache proxy)"
        ));
        log_line("losos-install: live nix output follows on this console");
        self.run_with_activity(
            "Substituting the system from the binary cache",
            "nixos-install",
            &[
                "--flake",
                &flake,
                "--no-root-passwd",
                "--option",
                "extra-substituters",
                substituters,
                "--option",
                "fallback",
                "false",
                "--option",
                "always-allow-substitutes",
                "true",
            ],
        )
    }

    /// Copy the flake to `/persist/etc/nixos` and make it a git repo, so the
    /// `git+file:///etc/nixos` auto-upgrade has something to track.
    fn lay_flake(&mut self, work: &Path, dest: &Path) -> anyhow::Result<()> {
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        if dest.exists() {
            std::fs::remove_dir_all(dest)?;
        }
        run_quiet(
            "cp",
            &["-a", &work.to_string_lossy(), &dest.to_string_lossy()],
        )?;
        run_quiet("chmod", &["-R", "u+w", &dest.to_string_lossy()])?;

        let d = dest.to_string_lossy().to_string();
        let git = |args: &[&str]| -> anyhow::Result<()> {
            let mut full = vec!["-C", &d];
            full.extend_from_slice(args);
            run_quiet("git", &full)
        };
        git(&["init", "-q"])?;
        git(&["add", "-A"])?;
        git(&[
            "-c",
            "user.email=losos@local",
            "-c",
            "user.name=losos-install",
            "commit",
            "-qm",
            "losos install",
        ])
    }

    fn copy_keyfile(&mut self, src: &Path, dst: &Path) -> anyhow::Result<()> {
        if let Some(dir) = dst.parent() {
            owner_only_dir(dir)?;
        }
        std::fs::copy(src, dst)
            .with_context(|| format!("copying {} to {}", src.display(), dst.display()))?;
        owner_only_file(dst)
    }

    /// Seal a LUKS2 token to the TPM2, unattended.
    ///
    /// `--unlock-key-file` authenticates with the keyfile the volume was just
    /// formatted with, so nothing is typed. `--tpm2-pcrs=` (empty) binds the
    /// token to no PCRs, on purpose: this box updates its firmware,
    /// bootloader and kernel unattended and has no shell to recover from,
    /// so a token bound to PCR 0 or 7 would
    /// lock the owner out on the first firmware update. What the chip buys
    /// without PCRs is that the disk alone (pulled, cloned, imaged) is
    /// unreadable; a thief who takes the whole box keeps the chip and is
    /// outside this threat model, as docs/security-model.md says.
    ///
    /// Inherited stdio: the tool prints what it sealed, and that belongs on
    /// the installer console.
    fn enroll_tpm(&mut self, device: &Path, keyfile: &Path) -> anyhow::Result<()> {
        let unlock = format!("--unlock-key-file={}", keyfile.display());
        self.run_with_activity(
            "Sealing the disk key to the TPM",
            "systemd-cryptenroll",
            &[
                "--tpm2-device=auto",
                "--tpm2-pcrs=",
                &unlock,
                &device.to_string_lossy(),
            ],
        )
    }

    /// Seal the keyfile with Clevis to the TPM2 and a Tang server.
    ///
    /// The keyfile goes in on stdin and the JWE comes out on stdout into a
    /// 0600 file, so the key is never an argument. The policy carries each
    /// server's thumbprint, so Clevis checks the advertisement against it and
    /// asks nothing; `-y` only covers the TPM2 pin's own question. A server
    /// that cannot be reached fails the install here, before the long copy.
    fn bind_tang(&mut self, keyfile: &Path, jwe: &Path, policy: &str) -> anyhow::Result<()> {
        use std::os::unix::fs::OpenOptionsExt;
        if let Some(dir) = jwe.parent() {
            owner_only_dir(dir)?;
        }
        let out = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(jwe)
            .with_context(|| format!("creating {}", jwe.display()))?;
        let input = std::fs::File::open(keyfile)
            .with_context(|| format!("opening {}", keyfile.display()))?;
        self.set_activity(Some("Sealing the disk key to the TPM and a Tang server"));
        let status = Command::new("clevis")
            .args(["encrypt", "sss", policy, "-y"])
            .stdin(input)
            .stdout(out)
            .status();
        self.set_activity(None);
        let status = status.context("running clevis")?;
        if !status.success() {
            let _ = std::fs::remove_file(jwe);
            bail!("clevis encrypt failed ({status}): is a Tang server reachable at the address given?");
        }
        Ok(())
    }

    fn log_info(&mut self, msg: &str) {
        log_line(msg);
    }
}

/// Build and push the registration commit (see
/// `IoInstall::register_provision` above).
fn register_box(stage: &Path, work: &Path, mirror: &str, name: &str) -> anyhow::Result<()> {
    use crate::autoprovision::{BRANCH, STAGE_OVERRIDES_FILE, TARGET_PATH};

    let (subject, body) = crate::autoprovision::provision_register_message(name);
    // A throwaway work tree: the clone of the flake dropped its .git on
    // purpose, and nothing of the installer repository may depend on this push.
    let scratch = stage.join("registration");
    let _ = std::fs::remove_dir_all(&scratch);
    std::fs::create_dir_all(&scratch).context("creating the registration scratch")?;

    let target_text = std::fs::read_to_string(work.join(TARGET_PATH))?;
    let overrides_text = std::fs::read_to_string(stage.join(STAGE_OVERRIDES_FILE))?;
    let [target_path, overrides_path] = crate::autoprovision::box_paths(name);
    atomic_write(&scratch.join(&target_path), target_text.as_bytes())?;
    atomic_write(&scratch.join(&overrides_path), overrides_text.as_bytes())?;

    let index = scratch.join("index");
    let git = |args: &[&str], index_env: bool| git_in(&scratch, args, index_env.then_some(&index));
    git(&["init", "-q", "."], false)?;
    git(
        &["config", "user.name", crate::config_repo::COMMITTER_NAME],
        false,
    )?;
    git(
        &["config", "user.email", crate::config_repo::COMMITTER_EMAIL],
        false,
    )?;

    // The parent, when the mirror still has a branch: a fast-forward only.
    if git(
        &[
            "fetch",
            "-q",
            "--depth",
            "1",
            mirror,
            &format!("refs/heads/{BRANCH}"),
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
            &format!("{commit}:refs/heads/{BRANCH}"),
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
/// NetworkManager is still coming up. Ctrl-C ends the wait (the login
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
    let parsed: LsblkOutput = serde_json::from_slice(&out.stdout).with_context(|| {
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
    /// UEFI, SecureBoot = 1: the firmware verified the medium's loader
    /// against its `db` before starting it, so the kernel, initrd and
    /// command line now running are the ones that were signed.
    Enabled,
    /// UEFI, SecureBoot = 0 (or no variable): nothing was verified.
    Disabled,
    /// Legacy BIOS: the feature does not exist there.
    Bios,
}

impl SecureBoot {
    /// Decode the variable's contents as the kernel exposes them in efivarfs.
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
pub fn tpm_present() -> bool {
    Path::new("/dev/tpmrm0").exists() || Path::new("/dev/tpm0").exists()
}

/// Fill in the environment-overridable defaults around the parsed CLI flags.
#[allow(clippy::too_many_arguments)]
pub fn options_from_env(
    tpm: bool,
    tang: Vec<Tang>,
    bios: Option<bool>,
    drives: Option<Vec<String>>,
    no_install: bool,
    disko_script: Option<PathBuf>,
    emit_target: Option<PathBuf>,
    gpg_keys: Vec<String>,
) -> Options {
    use crate::autoprovision::{MIRROR_BOX_ENV, MIRROR_URL_ENV, STAGE_ENV};
    Options {
        tpm,
        tang,
        bios: bios.unwrap_or_else(booted_in_bios),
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
        provision_stage: std::env::var(STAGE_ENV)
            .ok()
            .map(PathBuf::from)
            .filter(|p| !p.as_os_str().is_empty()),
        mirror: std::env::var(MIRROR_URL_ENV)
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        box_name: std::env::var(MIRROR_BOX_ENV)
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        // Set by the CLI from --edgeless.
        edgeless: false,
        // Set by the CLI from --host-name, or drawn there.
        host_name: String::new(),
    }
}

/// Ask the edge at `base` for a Tang key of this box's own
/// (`--tang-edge`, edge/registrar/src/tang.rs). The secret that later names
/// the box's owner to the edge is made here and written with the key's
/// address to `claim` (0600, `{"url", "claim"}`); the edge keeps only its
/// SHA-256. Runs before anything is planned, so an
/// edge that does not answer stops the install before any disk is touched.
pub fn request_edge_tang(base: &str, claim: &Path) -> anyhow::Result<Tang> {
    use rand::RngCore;
    use std::os::unix::fs::OpenOptionsExt;
    let base = crate::installer::edge_base(base).map_err(anyhow::Error::msg)?;
    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    let secret: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    let digest = ring::digest::digest(&ring::digest::SHA256, secret.as_bytes());
    let hash: String = digest.as_ref().iter().map(|b| format!("{b:02x}")).collect();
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
        owner_only_dir(dir)?;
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
        if let Some(why) = crate::installer::gpg_key_fault(&text) {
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
                key.user_ids
                    .first()
                    .map(String::as_str)
                    .unwrap_or("no user id")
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
/// (`crate::overrides::validate_apply`); the option-document and edge gates
/// run on the running box, before a take from the mirror ever lands.
///
/// The text must carry a signature ([`crate::mesh_sign::Seal`]) by one of
/// `trusted` (`--mesh-key`, or the medium's `LOSOS_MESH_TRUSTED_KEYS`), and
/// list that key in its own `losos.autoprovision.trustedKeys`, so the box it
/// installs goes on taking that box's word. An unsigned mirror, on any
/// transport, provisions nothing.
///
/// Returns the stage root, the directory the install plan lays from.
pub fn stage_provision(
    mirror: &str,
    name: &str,
    stage: &Path,
    trusted: &[String],
) -> anyhow::Result<PathBuf> {
    use crate::autoprovision::{remote_heads, BRANCH, OVERRIDES_PATH};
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
    let heads = remote_heads(&String::from_utf8_lossy(&out.stdout));
    if !heads.contains_key(BRANCH) {
        bail!(
            "the mirror {mirror} has no branch {BRANCH}: nothing to provision from. It is made by the first mesh box's sync (losos.autoprovision.enable), or `losos-ctl install` installs a stock box"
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
            &format!("refs/heads/{BRANCH}"),
        ],
        None,
    )?;
    let text = match git_in(
        &scratch,
        &["show", &format!("FETCH_HEAD:{OVERRIDES_PATH}")],
        None,
    ) {
        Ok(text) => text,
        Err(_) => bail!(
            "the mirror's {BRANCH} has no {OVERRIDES_PATH}: the mesh's shared configuration is missing - let a box's mesh sync seed it"
        ),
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
    let listed = crate::overrides::assignments(&text)
        .into_iter()
        .any(|(k, v)| {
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
    if let Err(why) = crate::overrides::validate_apply(&text) {
        bail!(
            "the mesh's shared configuration does not pass the Apply gate ({why}); fix it in a mesh box clone, push, and provision again"
        );
    }
    atomic_write(
        &stage.join(crate::autoprovision::STAGE_OVERRIDES_FILE),
        text.as_bytes(),
    )?;
    let info = serde_json::json!({ "name": name, "mirror": mirror });
    atomic_write(
        &stage.join(crate::autoprovision::STAGE_INFO_FILE),
        info.to_string().as_bytes(),
    )?;
    Ok(stage.to_path_buf())
}

/// Plan and run an install.
///
/// Devices are only enumerated when auto-detecting, so `--drives` works on a
/// machine where `lsblk` would fail or is absent. Under the splash the
/// panel shows the plan's steps, moving its mark as each one starts.
pub fn run_install(opts: &Options, splash: Option<Splash>) -> anyhow::Result<()> {
    let devs = match opts.drives {
        Some(_) => Vec::new(),
        None => read_block_devices()?,
    };
    let acts = plan_install(opts, &devs).map_err(|e| anyhow::anyhow!(e))?;
    let Some(splash) = splash.filter(|_| opts.emit_target.is_none()) else {
        return execute(&mut IoInstall::default(), &acts);
    };
    let (steps, owner) = install_screen::steps(&acts);
    let progress = Progress {
        steps,
        current: 0,
        drives: resolve_drives(opts, &devs).map_err(|e| anyhow::anyhow!(e))?,
        tpm: opts.tpm,
        network_wait: None,
        activity: Some("Preparing installer".into()),
    };
    splash.show(&install_screen::progress(&progress));
    let mut io = IoInstall {
        screen: Some((splash, progress)),
    };
    let mut noted = None;
    for (act, &step) in acts.iter().zip(&owner) {
        if let Some((splash, p)) = io.screen.as_mut() {
            if noted != Some(step) {
                noted = Some(step);
                if let Some(s) = p.steps.get(step) {
                    crate::install_report::note_step(s.doing, step + 1, p.steps.len());
                }
            }
            if p.current != step {
                p.current = step;
                splash.show(&install_screen::progress(p));
            }
        }
        execute(&mut io, std::slice::from_ref(act))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{flake_host, keyfile_text, wait_for_host, IoInstall, KEYFILE_RANDOM_BYTES};
    use crate::installer::Install;
    use std::time::Duration;

    #[test]
    fn keyfile_survives_bash_command_substitution() {
        // Every byte value, including NUL and newline, which bash's
        // `$(cat file)` would drop; the written text must carry none.
        let random: Vec<u8> = (0..=255u8).cycle().take(KEYFILE_RANDOM_BYTES).collect();
        let text = keyfile_text(&random);
        assert_eq!(text.len(), 2 * KEYFILE_RANDOM_BYTES);
        assert!(text.bytes().all(|b| b.is_ascii_hexdigit()), "{text}");
        // What `echo -n "$(cat file)"` hands cryptsetup at format time.
        let as_bash_sees_it: String = text.chars().filter(|&c| c != '\0').collect();
        assert_eq!(as_bash_sees_it.trim_end_matches('\n'), text);
        // And it is the random bytes, not a constant.
        assert_ne!(keyfile_text(&[1, 2, 3]), keyfile_text(&[3, 2, 1]));
    }

    #[test]
    fn a_generated_keyfile_is_hex_owner_only_and_left_alone_when_present() {
        use std::os::unix::fs::PermissionsExt;
        // No tempfile crate in this crate's dev-dependencies (a Cargo.lock
        // change means a new cargoHash); a pid-named dir under $TMPDIR does.
        let dir = std::env::temp_dir().join(format!("losos-keyfile-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("keys").join("persist-keyfile");
        IoInstall::default().ensure_keyfile(&path).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text.len(), 2 * KEYFILE_RANDOM_BYTES);
        assert!(text.bytes().all(|b| b.is_ascii_hexdigit()), "{text}");
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(
            std::fs::metadata(path.parent().unwrap())
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o700
        );
        // A second run keeps the key the volume was formatted with.
        IoInstall::default().ensure_keyfile(&path).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn secure_boot_state_is_read_from_the_variable_or_absent_under_bios() {
        use super::SecureBoot;
        // Four attribute bytes (NV+BS+RT), then the value.
        let on = [7, 0, 0, 0, 1];
        let off = [7, 0, 0, 0, 0];
        assert_eq!(
            SecureBoot::from_efivar(false, Some(&on)),
            SecureBoot::Enabled
        );
        assert_eq!(
            SecureBoot::from_efivar(false, Some(&off)),
            SecureBoot::Disabled
        );
        // No variable at all (firmware without Secure Boot support) is off.
        assert_eq!(SecureBoot::from_efivar(false, None), SecureBoot::Disabled);
        // A truncated variable never counts as enabled.
        assert_eq!(
            SecureBoot::from_efivar(false, Some(&[7, 0])),
            SecureBoot::Disabled
        );
        // Under BIOS the variable cannot exist and the answer is neither.
        assert_eq!(SecureBoot::from_efivar(true, Some(&on)), SecureBoot::Bios);
        assert!(SecureBoot::Enabled
            .banner()
            .starts_with("Secure Boot: enabled"));
        assert!(SecureBoot::Disabled
            .banner()
            .starts_with("Secure Boot: disabled"));
        assert!(SecureBoot::Bios.banner().contains("BIOS"));
    }

    #[test]
    fn wait_for_host_gives_up_with_a_clear_message() {
        // .invalid is reserved (RFC 6761) and never resolves.
        let err = wait_for_host("losos.invalid", Duration::ZERO, |_| {}).unwrap_err();
        assert!(err.to_string().contains("no network"), "{err}");
    }

    #[test]
    fn wait_for_host_returns_at_once_for_a_literal_address() {
        wait_for_host("127.0.0.1", Duration::ZERO, |_| {}).unwrap();
    }

    #[test]
    fn flake_host_covers_the_url_spellings() {
        let h = |u| flake_host(u);
        assert_eq!(
            h("https://github.com/dasmatus/losos.git").as_deref(),
            Some("github.com")
        );
        assert_eq!(
            h("git+https://github.com/dasmatus/losos").as_deref(),
            Some("github.com")
        );
        assert_eq!(
            h("https://example.org:8443/x.git").as_deref(),
            Some("example.org")
        );
        assert_eq!(
            h("ssh://git@example.org:2222/x.git").as_deref(),
            Some("example.org")
        );
        assert_eq!(
            h("git@github.com:dasmatus/losos.git").as_deref(),
            Some("github.com")
        );
        assert_eq!(
            h("https://user:pw@example.org/x").as_deref(),
            Some("example.org")
        );
        assert_eq!(h("file:///srv/losos"), None);
        assert_eq!(h("/srv/losos"), None);
        assert_eq!(h("./losos"), None);
    }
}
