//! What the edge asks for, as JSON in `LOSOS_MACHINE`.

use alloc::string::String;

use anyhow::{ensure, Context as _};
use serde::Deserialize;

/// Where the disk comes from the first time.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// A QCOW2 or raw image over https, plain or packed with xz or gzip.
    Http(String),
    /// A container image with the disk under `disk/`, `docker://…`.
    Registry(String),
}

/// One machine.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, losos_fields::Fields)]
#[fields(get(name, source, cpus, memory_mib, disk_gib, efi, emulate))]
#[serde(deny_unknown_fields)]
pub struct Spec {
    /// Its host name and cloud-init instance id.
    name: String,
    source: Source,
    cpus: u32,
    memory_mib: u64,
    disk_gib: u64,
    #[serde(default)]
    efi: bool,
    /// The port on this side that leads to the machine's port 80. Without
    /// one there is no way in from here.
    #[serde(default)]
    port: Option<u16>,
    /// Whether the box gives it a disk of tools, read-only
    /// ([`crate::Paths::tools`]). Only the box itself asks for one.
    #[serde(default)]
    tools: bool,
    /// Run in software where there is no KVM. Slow; for trying it out.
    #[serde(default)]
    emulate: bool,
}

impl Spec {
    /// Read the spec and check what ends up in an argument of QEMU's.
    ///
    /// # Errors
    /// It is not a spec, or a value is out of range.
    pub fn parse(text: &str) -> anyhow::Result<Self> {
        let spec: Self = serde_json::from_str(text).context("LOSOS_MACHINE is no machine")?;
        let plain = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
        ensure!(
            !spec.name.is_empty() && spec.name.len() < 64 && spec.name.bytes().all(plain),
            "the machine's name is not a host name"
        );
        let (Source::Http(from) | Source::Registry(from)) = &spec.source;
        let scheme = match spec.source {
            Source::Http(_) => "https://",
            Source::Registry(_) => "docker://",
        };
        ensure!(from.starts_with(scheme), "the image must be at {scheme}");
        ensure!(
            spec.cpus > 0 && spec.memory_mib > 0 && spec.disk_gib > 0,
            "a machine needs a processor, memory and a disk"
        );
        ensure!(spec.port != Some(0), "0 is no port");
        Ok(spec)
    }

    #[must_use]
    pub fn port(&self) -> Option<u16> {
        self.port
    }

    #[must_use]
    pub fn tools(&self) -> bool {
        self.tools
    }
}

#[cfg(test)]
mod tests;
