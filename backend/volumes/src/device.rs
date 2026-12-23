//! The commands that make a volume's disk a folder: `nbd-client`,
//! `mkfs.ext4`, `mount` and `umount`, from the unit's path.

use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{ensure, Context as _};
use tokio::process::Command;

use crate::record::Record;

/// The Docker account a volume is mounted for. On the disk files belong to
/// ids as a container sees them, 0 being its root, so they mean the same on
/// every box; the mount shows them as this box's ids for the account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub name: String,
    /// The daemon's user and group: a container's root.
    pub user: u32,
    pub group: u32,
    /// The first of its 65536 sub-ids: a container's id 1.
    pub first_sub_id: u32,
}

/// One of the box's NBD devices, connected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device(PathBuf);

impl Account {
    /// The name in the mesh of the volume this account calls `name`. Each
    /// account has names of its own, so none reaches another's volumes.
    ///
    /// # Errors
    /// `name` cannot name a volume.
    pub fn volume(&self, name: &str) -> anyhow::Result<String> {
        let fits = Record::valid_name(name) && name.len() <= 128;
        ensure!(fits, "{name:?} cannot name a volume");
        Ok(format!("{}.{name}", self.name))
    }

    /// What this account calls a volume of the mesh, if it is its own.
    #[must_use]
    pub fn own<'a>(&self, name: &'a str) -> Option<&'a str> {
        name.strip_prefix(self.name.as_str())?.strip_prefix('.')
    }

    fn id_map(&self) -> String {
        let (user, group, sub) = (self.user, self.group, self.first_sub_id);
        format!("u:0:{user}:1 g:0:{group}:1 b:1:{sub}:65536")
    }
}

impl Device {
    async fn run(program: &str, args: &[&str]) -> anyhow::Result<()> {
        let done = Command::new(program).args(args).output().await;
        let done = done.with_context(|| format!("{program} did not start"))?;
        let said = String::from_utf8_lossy(&done.stderr);
        ensure!(done.status.success(), "{program}: {}", said.trim());
        Ok(())
    }

    /// The name the kernel knows a volume's device by.
    fn label(record: &Record) -> String {
        format!("losos-{}", record.id)
    }

    fn all() -> std::io::Result<Vec<PathBuf>> {
        let mut found = Vec::new();
        for entry in std::fs::read_dir("/sys/block")? {
            let path = entry?.path();
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            if name.starts_with("nbd") {
                found.push(path.clone());
            }
        }
        found.sort();
        Ok(found)
    }

    fn node(sys: &Path) -> PathBuf {
        Path::new("/dev").join(sys.file_name().unwrap_or_default())
    }

    /// Connect a free device to the disk served on `socket`. Not to be
    /// called twice at once: both would find the same one free.
    ///
    /// # Errors
    /// No device is free, or the kernel refuses.
    pub async fn connect(socket: &Path, record: &Record) -> anyhow::Result<Self> {
        let free = Self::all()?
            .into_iter()
            .find(|sys| !sys.join("pid").exists());
        let node = Self::node(&free.context("no NBD device is free")?);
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
        Ok(Self(node))
    }

    /// Let the kernel's end of the disk go.
    ///
    /// # Errors
    /// `nbd-client`'s.
    pub async fn disconnect(&self) -> anyhow::Result<()> {
        Self::run("nbd-client", &["-d", &self.0.to_string_lossy()]).await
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
        let (tree, name) = (tree.to_string_lossy(), self.0.to_string_lossy());
        let lazy = "nodiscard,lazy_itable_init=1,lazy_journal_init=1";
        let args = ["-q", "-F", "-m", "0", "-E", lazy, "-d", &tree, &name];
        Self::run("mkfs.ext4", &args).await
    }

    /// Mount the disk on the folder `at` with ids as `account`'s containers have them.
    ///
    /// # Errors
    /// `mount`'s.
    pub async fn mount(&self, at: &Path, account: &Account) -> anyhow::Result<()> {
        let options = format!(
            "nosuid,nodev,noatime,discard,errors=remount-ro,X-mount.idmap={}",
            account.id_map()
        );
        let (name, at) = (self.0.to_string_lossy(), at.to_string_lossy());
        Self::run("mount", &["-t", "ext4", "-o", &options, &name, &at]).await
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
        for sys in Self::all()? {
            let label = std::fs::read_to_string(sys.join("backend")).unwrap_or_default();
            if label.starts_with("losos-") {
                Self(Self::node(&sys)).disconnect().await?;
            }
        }
        Ok(())
    }
}
