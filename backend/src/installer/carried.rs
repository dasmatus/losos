//! The plan for a medium that carries its finished system: the box's own
//! plan, with the clone and the evaluation left out.

use super::{Extra, Options, LUKS_HEADER_DEVICE};
use losos_install_core::{Drives, Format, Paths, System, Until};
use losos_installer_core::carried::Carried;
use losos_installer_core::screen::Product;
use std::path::{Path, PathBuf};

impl Options {
    /// The system the medium carries, if it does.
    pub(crate) fn carried_by_medium() -> Option<Carried> {
        std::env::var(Carried::variable())
            .ok()
            .filter(|folder| !folder.is_empty())
            .map(Carried::new)
    }

    /// What this install makes of the PC.
    #[must_use]
    pub fn product(&self) -> Product {
        match self.carried {
            Some(_) => Product::Gateway,
            None => Product::Box,
        }
    }

    /// The name of the new machine when none was asked for: a box draws one,
    /// a carried system has its own (nix/edge-installer/pc.nix).
    #[must_use]
    pub fn first_name(&self) -> String {
        match self.carried {
            Some(_) => "losos-edge".to_owned(),
            None => crate::host_name::HostName::pick(rand::random())
                .value()
                .clone(),
        }
    }

    /// The system a link on the medium leads to. Nix makes a profile of the
    /// whole store path it is given, which for the link is the folder of all
    /// four systems.
    pub(super) fn store_path(link: String) -> PathBuf {
        std::fs::canonicalize(&link).unwrap_or_else(|_| PathBuf::from(link))
    }

    /// common's options for a carried system on `drives`. Its root is the
    /// encrypted volume itself, so there is no `/persist` under the mount.
    pub(super) fn carried_core(
        &self,
        carried: &Carried,
        drives: &[String],
    ) -> Result<losos_install_core::Options<Extra>, String> {
        if !self.tang.is_empty() || self.provision_stage.is_some() {
            return Err("this medium installs the system it carries; it takes no Tang server and no mesh settings".to_owned());
        }
        let mount = Path::new("/mnt");
        let device = Path::new(LUKS_HEADER_DEVICE);
        Ok(losos_install_core::Options {
            drives: Drives::Named(drives.to_vec()),
            unlock: self.unlock(),
            paths: Paths {
                store: (mount.join("nix"), mount.join("nix")),
                persist_keys: mount.join("etc/keys"),
                config: mount.join("etc/nixos"),
                ..Paths::impermanent(mount, "persist", &self.keyfile, device)
            },
            config: None,
            work: self.flake_work.clone(),
            target: None,
            format: Format::Script(PathBuf::from(carried.layout(self.firmware, drives.len())?)),
            system: System::Closure(Self::store_path(carried.system(self.firmware, self.tpm))),
            until: if self.no_install {
                Until::Mounted
            } else {
                Until::Installed
            },
            persist_secrets: Vec::new(),
            before_format: vec![Extra::PointDrives(Carried::links(drives))],
            after_install: Vec::new(),
        })
    }
}
