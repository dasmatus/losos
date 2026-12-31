//! The install image this box offers new PCs: where it is, and building a new
//! one when the box's configuration tree moved on.

use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::Context as _;
use losos_gateway_core::installs::Image;

use crate::io_backend::{atomic_write, env_or};

/// The image, and what it is built from.
pub(super) struct OwnImage {
    /// The box's configuration repository.
    repo: PathBuf,
    /// Where the link to the image and its stamp are.
    dir: PathBuf,
    /// An image made elsewhere, which this box then offers as it is.
    prepared: Option<PathBuf>,
}

impl OwnImage {
    /// The image of the tree in `repo`.
    pub(super) fn of(repo: PathBuf) -> Self {
        Self {
            repo,
            dir: env_or("LOSOS_NETBOOT_DIR", "/var/lib/losos-netboot").into(),
            prepared: std::env::var_os("LOSOS_NETBOOT_IMAGE").map(PathBuf::from),
        }
    }

    /// The image as this box serves it on `address`, once there is one.
    pub(super) fn at(&self, address: Ipv4Addr) -> Option<Image> {
        Self::read(&self.have()?, address)
    }

    /// Build the image again when the tree has changed since the last one.
    /// Whether a new one was built.
    pub(super) fn renew(&self) -> anyhow::Result<bool> {
        if self.prepared.is_some() {
            return Ok(false);
        }
        let now = self.revision()?;
        let stamp = self.dir.join("revision");
        let same = || std::fs::read_to_string(&stamp).is_ok_and(|old| old == now);
        if self.have().is_some() && same() {
            return Ok(false);
        }
        self.build()?;
        atomic_write(&stamp, now.as_bytes())?;
        Ok(true)
    }

    /// Where the image is now.
    fn have(&self) -> Option<PathBuf> {
        let link = self.prepared.clone();
        let link = link.unwrap_or_else(|| self.dir.join("image"));
        std::fs::canonicalize(link).ok()
    }

    /// The image in the folder `at`, as nginx serves it under the folder's
    /// name.
    pub(super) fn read(at: &Path, address: Ipv4Addr) -> Option<Image> {
        let cmdline = std::fs::read_to_string(at.join("cmdline")).ok()?;
        let id = at.file_name()?.to_str()?;
        let image = Image::build()
            .address(address)
            .id(id.to_string())
            .cmdline(cmdline.trim().to_string())
            .done();
        image.is_plain().then_some(image)
    }

    /// The last commit that touched more than this box's own two files, which
    /// the image does not hold.
    fn revision(&self) -> anyhow::Result<String> {
        let out = Command::new("git")
            .arg("-C")
            .arg(&self.repo)
            .args(["log", "-1", "--format=%H", "--", "."])
            .args([":!modules/overrides.nix", ":!modules/install-target.nix"])
            .output()
            .context("running git")?;
        let why = String::from_utf8_lossy(&out.stderr);
        anyhow::ensure!(out.status.success(), "git log: {}", why.trim());
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    }

    fn build(&self) -> anyhow::Result<()> {
        let image = "nixosConfigurations.netboot.config.system.build.netbootImage";
        let status = Command::new("nix")
            .args(["build", "--no-write-lock-file", "--out-link"])
            .arg(self.dir.join("image"))
            .arg(format!("git+file://{}#{image}", self.repo.display()))
            .status()
            .context("running nix")?;
        anyhow::ensure!(status.success(), "the image did not build: {status}");
        Ok(())
    }
}
