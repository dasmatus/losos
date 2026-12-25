//! Where a machine keeps its files.

use alloc::format;
use alloc::string::String;

/// The folders of one machine.
#[derive(Debug, Clone)]
pub struct Paths {
    /// The service's volume: what survives a restart.
    disk: String,
    /// In memory, gone with the container.
    run: String,
    secret: String,
    tools: String,
    firmware: String,
}

impl Paths {
    /// The folders the image and the service's spec set up.
    #[must_use]
    pub fn in_container() -> Self {
        Self {
            disk: "/disk".into(),
            run: "/run/machine".into(),
            secret: "/run/secrets/user-data".into(),
            tools: "/run/tools.img".into(),
            firmware: "/share/firmware".into(),
        }
    }

    /// A machine whose volume is `disk`.
    #[must_use]
    pub fn on(disk: &str) -> Self {
        Self {
            disk: disk.into(),
            ..Self::in_container()
        }
    }

    #[must_use]
    pub fn volume(&self) -> &str {
        &self.disk
    }

    #[must_use]
    pub fn run(&self) -> &str {
        &self.run
    }

    /// The disk of tools of a machine that has one ([`crate::Spec::tools`]).
    #[must_use]
    pub fn tools(&self) -> &str {
        &self.tools
    }

    /// The machine's disk, there once its image is fetched and checked.
    #[must_use]
    pub fn root_disk(&self) -> String {
        format!("{}/root.qcow2", self.disk)
    }

    /// The download, kept over a restart so it can go on.
    #[must_use]
    pub fn fetching(&self) -> String {
        format!("{}/fetch.part", self.disk)
    }

    /// The whole image, until the disk is made from it.
    #[must_use]
    pub fn fetched(&self) -> String {
        format!("{}/fetched.img", self.disk)
    }

    /// The image unpacked, until it takes the place of the packed one.
    #[must_use]
    pub fn unpacked(&self) -> String {
        format!("{}/fetched.plain", self.disk)
    }

    /// The layers of a container image, while its disk is looked for.
    #[must_use]
    pub fn layers(&self) -> String {
        format!("{}/layers", self.disk)
    }

    /// What a start cut short was writing.
    #[must_use]
    pub fn half_made(&self) -> [String; 2] {
        [self.unpacked(), self.draft()]
    }

    /// The download, whole or not.
    #[must_use]
    pub fn arrived(&self) -> [String; 2] {
        [self.fetched(), self.fetching()]
    }

    /// A disk in the making.
    #[must_use]
    pub fn draft(&self) -> String {
        format!("{}/root.part", self.disk)
    }

    /// The room that is taken for what is still to come ([`crate::Room`]).
    #[must_use]
    pub fn held(&self) -> String {
        format!("{}/held", self.disk)
    }

    /// How often the disk was begun ([`crate::Count`]).
    #[must_use]
    pub fn tries(&self) -> String {
        format!("{}/tries", self.disk)
    }

    /// The machine's own UEFI settings.
    #[must_use]
    pub fn efi_vars(&self) -> String {
        format!("{}/efivars.fd", self.disk)
    }

    #[must_use]
    pub fn efi_code(&self) -> String {
        format!("{}/OVMF_CODE.fd", self.firmware)
    }

    #[must_use]
    pub fn efi_vars_blank(&self) -> String {
        format!("{}/OVMF_VARS.fd", self.firmware)
    }

    #[must_use]
    pub fn seed(&self) -> String {
        format!("{}/seed.img", self.run)
    }

    /// The folder the seed's files are written in first.
    #[must_use]
    pub fn seed_files(&self) -> String {
        format!("{}/seed", self.run)
    }

    #[must_use]
    pub fn monitor(&self) -> String {
        format!("{}/monitor.sock", self.run)
    }

    #[must_use]
    pub fn user_data(&self) -> &str {
        &self.secret
    }
}
