//! LosOS's console [`Runner`]: long commands in a pseudo-terminal mirrored to
//! tty2, short ones quietly, each with the splash's activity line; the clone
//! waits for a network and retries; notes and [`Extra`] use the installer's words.

use crate::install_screen::{self, Progress};
use crate::installer::{Extra, Options};
use crate::installer_io::{self, Splash};
use crate::io_backend::atomic_write;
use anyhow::{bail, Context};
use losos_install_core::{Activity, Error, Note, Runner};
use std::path::Path;
use std::process::Command;

/// The production runner, and the boot screen it reports to when the
/// medium's splash hosts it.
pub struct Console {
    /// The install's options, for the notes' words.
    pub opts: Options,
    /// The splash and what it shows, when there is one.
    pub screen: Option<(Splash, Progress)>,
    pub(crate) current: usize,
    pub(crate) activity: Option<String>,
    pub(crate) network_wait: Option<u64>,
}

impl Console {
    /// Show `activity` under the current step, or none.
    pub fn set_activity(&mut self, activity: Option<&str>) {
        self.activity = activity.map(str::to_owned);
        if let Some((splash, progress)) = self.screen.as_mut() {
            progress.activity.clone_from(&self.activity);
            splash.show(&install_screen::progress(progress));
        }
        crate::install_watch::Watch::update_progress(
            self.current,
            self.activity.clone(),
            self.network_wait,
        );
    }

    pub fn set_current(&mut self, current: usize) {
        self.current = current;
        self.sync_watch();
    }

    pub fn set_network_wait(&mut self, secs: Option<u64>) {
        self.network_wait = secs;
        if let Some((splash, progress)) = self.screen.as_mut() {
            progress.network_wait = secs;
            splash.show(&install_screen::progress(progress));
        }
        self.sync_watch();
    }

    fn sync_watch(&self) {
        crate::install_watch::Watch::update_progress(
            self.current,
            self.activity.clone(),
            self.network_wait,
        );
    }

    /// Run a long command live with `activity` on the screen.
    fn live(&mut self, activity: &str, argv: &[String]) -> anyhow::Result<()> {
        self.set_activity(Some(activity));
        let result =
            Console::split(argv).and_then(|(exe, args)| installer_io::run_live(exe, &args));
        self.set_activity(None);
        result
    }

    /// A command line as the program and its arguments.
    fn split(argv: &[String]) -> anyhow::Result<(&str, Vec<&str>)> {
        let (exe, rest) = argv.split_first().context("an empty command")?;
        Ok((exe.as_str(), rest.iter().map(String::as_str).collect()))
    }

    /// One command of the plan, by what it does.
    fn command(&mut self, argv: &[String], activity: Activity) -> anyhow::Result<()> {
        match activity {
            Activity::Fetch => self.clone_flake(argv),
            Activity::Format if argv.first().is_some_and(|exe| exe == "disko") => {
                self.live("Partitioning, encrypting and mounting disks", argv)
            }
            Activity::Format => self.live("Partitioning and formatting disks", argv),
            Activity::Seal => {
                installer_io::log_line(
                    "losos-install: sealing the disk key to the TPM2 (systemd-cryptenroll)",
                );
                self.live("Sealing the disk key to the TPM", argv)
            }
            Activity::Install => {
                installer_io::log_line("losos-install: starting nixos-install");
                installer_io::log_line(
                    "losos-install: substituters http://127.0.0.1:8787 (GHCR cache proxy)",
                );
                installer_io::log_line("losos-install: live nix output follows on this console");
                self.live("Substituting the system from the binary cache", argv)
            }
            Activity::Mount | Activity::Lay => {
                Console::split(argv).and_then(|(exe, args)| installer_io::run_quiet(exe, &args))
            }
        }
    }

    /// One of LosOS's own steps.
    fn extra(&mut self, step: &Extra) -> anyhow::Result<()> {
        match step {
            Extra::Log(text) => {
                installer_io::log_line(text);
                Ok(())
            }
            Extra::LayProvision(stage, work) => {
                self.set_activity(Some("Reading the mesh's configuration"));
                let done = Console::lay_provision(stage, work);
                self.set_activity(None);
                done
            }
            Extra::NameBox(work, name) => Console::name_box(work, name),
            Extra::HandOver(path, text) => atomic_write(path, text.as_bytes()),
            Extra::RegisterProvision(stage, work, mirror, name) => {
                self.set_activity(Some("Recording the box on the mirror"));
                Console::register_provision(stage, work, mirror, name);
                self.set_activity(None);
                Ok(())
            }
        }
    }

    /// The failure as the install reports it.
    fn failed(cause: &anyhow::Error) -> Error {
        Error::Custom(format!("{cause:#}"))
    }
}

impl Runner for Console {
    type Extra = Extra;

    fn run(&mut self, argv: &[String], activity: Activity) -> Result<(), Error> {
        self.command(argv, activity)
            .map_err(|e| Console::failed(&e))
    }

    fn note(&mut self, note: &Note) {
        installer_io::log_line(&self.opts.note_text(note));
    }

    fn custom(&mut self, step: &Extra) -> Result<(), Error> {
        self.extra(step).map_err(|e| Console::failed(&e))
    }

    /// Seal the keyfile with Clevis to the TPM2 and the Tang servers: the key
    /// in on stdin, the JWE out into a 0600 file, never an argument. The policy
    /// carries each server's thumbprint, so Clevis asks nothing (`-y` covers
    /// the TPM2 pin's question). An unreachable server fails before the copy.
    fn seal(
        &mut self,
        argv: &[String],
        input: &Path,
        output: &Path,
        _activity: Activity,
    ) -> Result<(), Error> {
        installer_io::log_line(
            "losos-install: sealing the disk key to the TPM2 and a Tang server (clevis)",
        );
        self.set_activity(Some("Sealing the disk key to the TPM and a Tang server"));
        let sealed = Console::clevis(argv, input, output);
        self.set_activity(None);
        sealed.map_err(|e| Console::failed(&e))
    }
}

impl Console {
    /// `argv` with `input` on stdin and stdout into `output`, removed again
    /// on a failure.
    fn clevis(argv: &[String], input: &Path, output: &Path) -> anyhow::Result<()> {
        use std::os::unix::fs::OpenOptionsExt;
        let (exe, rest) = Console::split(argv)?;
        let out = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(output)
            .with_context(|| format!("creating {}", output.display()))?;
        let stdin =
            std::fs::File::open(input).with_context(|| format!("opening {}", input.display()))?;
        let status = Command::new(exe)
            .args(rest)
            .stdin(stdin)
            .stdout(out)
            .status()
            .context("running clevis")?;
        if !status.success() {
            let _ = std::fs::remove_file(output);
            bail!("clevis encrypt failed ({status}): is a Tang server reachable at the address given?");
        }
        Ok(())
    }
}
