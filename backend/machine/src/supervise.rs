//! The life of one machine: disk, seed, QEMU, and a clean end.

use std::os::unix::fs::PermissionsExt as _;
use std::process::ExitStatus;
use std::time::Duration;

use anyhow::{bail, ensure, Context as _};
use tokio::process::Child;
use tokio::signal::unix::{signal, Signal, SignalKind};

use crate::disk::Disk;
use crate::paths::Paths;
use crate::qemu::{Engine, Qemu};
use crate::qmp::Qmp;
use crate::seed::Seed;
use crate::spec::Spec;

/// One machine and where its files are.
pub(crate) struct Machine {
    spec: Spec,
    paths: Paths,
}

impl Machine {
    #[must_use]
    pub(crate) fn new(spec: Spec, paths: Paths) -> Self {
        Self { spec, paths }
    }

    /// Run the machine until it ends or Swarm stops it. A guest that
    /// switches itself off ends the task, and Swarm starts it again.
    ///
    /// # Errors
    /// The disk cannot be made, or QEMU fails.
    pub(crate) async fn run(self) -> anyhow::Result<()> {
        let mut stop = signal(SignalKind::terminate())?;
        let engine = self.engine()?;
        tokio::select! {
            made = self.prepare() => made?,
            _ = stop.recv() => return Ok(()),
        }
        let qemu = Qemu {
            spec: &self.spec,
            paths: &self.paths,
            engine,
        };
        println!("starting the machine");
        let mut child = qemu
            .program()
            .as_guest()
            .kill_on_drop(true)
            .spawn()
            .context("starting QEMU")?;
        let ended = tokio::select! {
            ended = child.wait() => ended?,
            _ = stop.recv() => self.shut_down(&mut child, &mut stop).await?,
        };
        ensure!(ended.success(), "QEMU ended with {ended}");
        Ok(())
    }

    async fn prepare(&self) -> anyhow::Result<()> {
        let run = self.paths.run();
        std::fs::create_dir_all(run)?;
        // QEMU makes its socket here; nobody else in the container writes.
        std::fs::set_permissions(run, std::fs::Permissions::from_mode(0o1777))?;
        Disk {
            spec: &self.spec,
            paths: &self.paths,
        }
        .ready()
        .await?;
        Seed {
            name: &self.spec.name,
            paths: &self.paths,
        }
        .write()
        .await
    }

    /// KVM where this task can open it, software only when asked for.
    fn engine(&self) -> anyhow::Result<Engine> {
        let kvm = std::fs::File::options()
            .read(true)
            .write(true)
            .open("/dev/kvm");
        match kvm {
            Ok(_) if !self.spec.emulate => Ok(Engine::Kvm),
            _ if self.spec.emulate => Ok(Engine::Software),
            _ => bail!("this box has no KVM, so it cannot run the machine"),
        }
    }

    /// Press the power button and wait. Swarm kills the task when its own
    /// patience ends; a second stop kills the machine at once.
    async fn shut_down(&self, child: &mut Child, stop: &mut Signal) -> anyhow::Result<ExitStatus> {
        println!("switching the machine off");
        if let Err(why) = Qmp::power_button(&self.paths.monitor()).await {
            eprintln!("the power button does not work: {why:#}");
            child.kill().await?;
        }
        tokio::select! {
            ended = child.wait() => return Ok(ended?),
            () = tokio::time::sleep(Duration::from_secs(80)) => {}
            _ = stop.recv() => {}
        }
        eprintln!("the machine did not switch off in time");
        child.kill().await?;
        Ok(child.wait().await?)
    }
}

impl Drop for Machine {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(self.paths.seed());
    }
}
