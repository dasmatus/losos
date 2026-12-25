//! Starting docker-mesh on demand. A box that is not in the mesh at boot
//! runs no mesh daemon (modules/docker.nix), so the LAN's Swarm buttons
//! start it the first time someone starts or joins a Swarm; after that a
//! path unit starts it at every boot while the Swarm's state is on disk.

use super::{Daemon, Engine};
use std::process::Command;
use std::time::{Duration, Instant};

impl Daemon {
    /// Whether lososd may start this daemon itself (`LOSOS_DOCKER_MESH_ON_DEMAND`).
    #[must_use]
    pub fn on_demand() -> bool {
        std::env::var_os("LOSOS_DOCKER_MESH_ON_DEMAND").is_some()
    }

    /// Mark that docker-mesh's Swarm comes from the LAN's Swarm buttons, not
    /// the mesh: off the mesh, losos-swarm-move sets any unmarked Swarm aside
    /// (modules/docker/swarm-move.nix). The mark is in lososd's own folder,
    /// where docker-mesh cannot write.
    pub fn mark_lan() {
        if let Err(e) = std::fs::write("/var/lib/losos/swarm-lan", b"") {
            tracing::warn!("swarm: could not mark the LAN's Swarm: {e}");
        }
    }

    /// Whether this daemon's socket is there to ask.
    #[must_use]
    pub fn is_up(&self) -> bool {
        self.socket().exists() && self.swarm().is_ok()
    }

    fn mesh_unit(verb: &str) -> anyhow::Result<()> {
        let status = Command::new("systemctl")
            .args([verb, "--no-block", "losos-docker-mesh.service"])
            .status()?;
        anyhow::ensure!(status.success(), "systemctl could not {verb} docker-mesh");
        Ok(())
    }

    /// Restart docker-mesh, whose Swarm part Docker has stopped for good.
    ///
    /// # Errors
    /// systemctl refuses.
    pub(super) fn restart_mesh(&self) -> anyhow::Result<()> {
        tracing::warn!(
            "swarm: restarting docker-mesh, {} stopped its Swarm",
            self.socket().display()
        );
        Self::mesh_unit("restart")
    }

    /// Start docker-mesh if it is not running and lososd may, and wait until
    /// it answers, at most `limit`.
    ///
    /// # Errors
    /// systemctl refuses, or the daemon does not answer in time.
    pub fn wake(&self, limit: Duration) -> anyhow::Result<()> {
        if self.is_up() || !Self::on_demand() {
            return Ok(());
        }
        Self::mesh_unit("start")?;
        let started = Instant::now();
        while started.elapsed() < limit {
            if self.is_up() {
                tracing::info!("swarm: started docker-mesh for the LAN's Swarm");
                return Ok(());
            }
            std::thread::sleep(Duration::from_secs(2));
        }
        anyhow::bail!("docker-mesh did not answer within {} s", limit.as_secs())
    }
}
