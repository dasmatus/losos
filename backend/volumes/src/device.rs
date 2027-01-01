//! The commands that make a volume's disk a folder: `nbd-client`,
//! `mkfs.ext4`, `mount` and `umount`, from the unit's path.

use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{ensure, Context as _};
use tokio::process::Command;

pub use losos_volumes_core::account::Account;

use crate::record::Record;

/// One of the box's NBD devices, connected.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(node), set(seal))]
pub struct Device {
    node: PathBuf,
    /// The name of the opened disk over it, for a sealed volume.
    seal: Option<String>,
}

impl Device {
    pub(crate) async fn run(program: &str, args: &[&str]) -> anyhow::Result<()> {
        let done = Command::new(program).args(args).output().await;
        let done = done.with_context(|| format!("{program} did not start"))?;
        let said = String::from_utf8_lossy(&done.stderr);
        ensure!(done.status.success(), "{program}: {}", said.trim());
        Ok(())
    }

    /// The name the kernel knows a volume's device by.
    fn label(record: &Record) -> String {
        format!("losos-{}", record.id())
    }

    /// The disk a filesystem goes on.
    #[must_use]
    pub fn disk(&self) -> PathBuf {
        let opened = self.seal.as_deref().map(Self::opened);
        opened.unwrap_or_else(|| self.node.clone())
    }

    /// Connect a free device to the disk served on `socket`. Not to be
    /// called twice at once: both would find the same one free.
    ///
    /// # Errors
    /// No device is free, or the kernel refuses.
    pub async fn connect(socket: &Path, record: &Record) -> anyhow::Result<Self> {
        let node = Self::spare()?;
        let (socket, name) = (socket.to_string_lossy(), node.to_string_lossy());
        let label = Self::label(record);
        let args = [
            "-unix",
            &socket,
            &name,
            "-block-size",
            "4096",
            "-identifier",
            &label,
        ];
        Self::run("nbd-client", &args).await?;
        Ok(Self { node, seal: None })
    }

    /// Let the kernel's end of the disk go.
    ///
    /// # Errors
    /// `nbd-client`'s.
    pub async fn disconnect(&self) -> anyhow::Result<()> {
        if let Some(name) = &self.seal {
            Self::close_seal(name).await;
        }
        Self::run("nbd-client", &["-d", &self.node.to_string_lossy()]).await
    }

    /// Put an empty ext4 on the disk. The volume is its folder `data`,
    /// empty without ext4's `lost+found`, and open to a container's users.
    ///
    /// # Errors
    /// `mkfs.ext4`'s.
    pub async fn format(&self, scratch: &Path) -> anyhow::Result<()> {
        let tree = scratch.join("empty");
        let data = tree.join("data");
        std::fs::create_dir_all(&data)?;
        for folder in [&tree, &data] {
            std::fs::set_permissions(folder, Permissions::from_mode(0o755))?;
        }
        let (tree, disk) = (tree.to_string_lossy(), self.disk());
        let disk = disk.to_string_lossy();
        let lazy = "nodiscard,lazy_itable_init=1,lazy_journal_init=1";
        let args = ["-q", "-F", "-m", "0", "-E", lazy, "-d", &tree, &disk];
        Self::run("mkfs.ext4", &args).await
    }

    /// Mount the disk of `volume` on the folder `at`.
    ///
    /// # Errors
    /// `mount`'s.
    pub async fn mount(&self, at: &Path, account: &Account, volume: &Record) -> anyhow::Result<()> {
        let options = account.mount_options(volume);
        let (disk, at) = (self.disk(), at.to_string_lossy());
        let disk = disk.to_string_lossy();
        Self::run("mount", &["-t", "ext4", "-o", &options, &disk, &at]).await
    }

    /// Unmount `at`, trying for a while when something still uses it.
    ///
    /// # Errors
    /// It is still in use.
    pub async fn unmount(at: &Path) -> anyhow::Result<()> {
        let name = at.to_string_lossy();
        let mut last = Ok(());
        for _ in 0..10 {
            last = Self::run("umount", &[&name]).await;
            if last.is_ok() {
                return Ok(());
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
        last
    }

    /// Take `at` out of sight at once, whoever still uses it.
    pub async fn detach(at: &Path) {
        if let Err(error) = Self::run("umount", &["-l", &at.to_string_lossy()]).await {
            tracing::warn!("{error:#}");
        }
    }

    /// Have the kernel write out what it holds for `at`.
    ///
    /// # Errors
    /// The disk does not take it, or not within half a minute.
    pub async fn sync(at: &Path) -> anyhow::Result<()> {
        let folder = std::fs::File::open(at)?;
        let syncing = tokio::task::spawn_blocking(move || rustix::fs::syncfs(folder));
        let done = tokio::time::timeout(Duration::from_secs(30), syncing).await;
        Ok(done.context("the disk is too slow")???)
    }

    /// Clear what an earlier run of this service left: its mounts under
    /// `root`, whose disks went away with it, and their devices.
    ///
    /// # Errors
    /// The kernel's lists cannot be read.
    pub async fn clear(root: &Path) -> anyhow::Result<()> {
        let mounts = std::fs::read_to_string("/proc/self/mounts")?;
        let places = mounts.lines().filter_map(|line| line.split(' ').nth(1));
        for at in places.map(Path::new).filter(|at| at.starts_with(root)) {
            Self::detach(at).await;
        }
        Self::close_seals().await?;
        for sys in Self::all()? {
            let label = std::fs::read_to_string(sys.join("backend")).unwrap_or_default();
            if label.starts_with("losos-") {
                let node = Self::node_of(&sys);
                Self { node, seal: None }.disconnect().await?;
            }
        }
        Ok(())
    }
}
