//! Where a machine keeps its files.

use std::path::{Path, PathBuf};

/// The folders of one machine.
#[derive(Debug, Clone)]
pub(crate) struct Paths {
    /// The service's volume: what survives a restart.
    disk: PathBuf,
    /// In memory, gone with the container.
    run: PathBuf,
    secret: PathBuf,
    firmware: PathBuf,
}

impl Paths {
    /// The folders the image and the service's spec set up.
    #[must_use]
    pub(crate) fn in_container() -> Self {
        Self {
            disk: "/disk".into(),
            run: "/run/machine".into(),
            secret: "/run/secrets/user-data".into(),
            firmware: "/share/firmware".into(),
        }
    }

    /// A machine whose volume is `disk`.
    #[cfg(test)]
    pub(crate) fn on(disk: &Path) -> Self {
        Self {
            disk: disk.into(),
            ..Self::in_container()
        }
    }

    pub(crate) fn volume(&self) -> &Path {
        &self.disk
    }

    pub(crate) fn run(&self) -> &Path {
        &self.run
    }

    /// The machine's disk, there once its image is fetched and checked.
    pub(crate) fn root_disk(&self) -> PathBuf {
        self.disk.join("root.qcow2")
    }

    /// The download, kept over a restart so it can go on.
    pub(crate) fn fetching(&self) -> PathBuf {
        self.disk.join("fetch.part")
    }

    /// The whole image, until the disk is made from it.
    pub(crate) fn fetched(&self) -> PathBuf {
        self.disk.join("fetched.img")
    }

    /// A disk in the making.
    pub(crate) fn draft(&self) -> PathBuf {
        self.disk.join("root.part")
    }

    /// The room that is taken for what is still to come ([`crate::hold::Hold`]).
    pub(crate) fn held(&self) -> PathBuf {
        self.disk.join("held")
    }

    /// How often the disk was begun ([`crate::tries::Tries`]).
    pub(crate) fn tries(&self) -> PathBuf {
        self.disk.join("tries")
    }

    /// The machine's own UEFI settings.
    pub(crate) fn efi_vars(&self) -> PathBuf {
        self.disk.join("efivars.fd")
    }

    pub(crate) fn efi_code(&self) -> PathBuf {
        self.firmware.join("OVMF_CODE.fd")
    }

    pub(crate) fn efi_vars_blank(&self) -> PathBuf {
        self.firmware.join("OVMF_VARS.fd")
    }

    pub(crate) fn seed(&self) -> PathBuf {
        self.run.join("seed.img")
    }

    pub(crate) fn monitor(&self) -> PathBuf {
        self.run.join("monitor.sock")
    }

    pub(crate) fn user_data(&self) -> &Path {
        &self.secret
    }
}
