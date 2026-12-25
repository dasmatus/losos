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
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    /// Its host name and cloud-init instance id.
    pub name: String,
    pub source: Source,
    pub cpus: u32,
    pub memory_mib: u64,
    pub disk_gib: u64,
    #[serde(default)]
    pub efi: bool,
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
    pub emulate: bool,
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
mod tests {
    use super::{Source, Spec};
    use alloc::{format, string::String};

    fn with(name: &str, source: &str) -> String {
        format!(
            r#"{{"name":"{name}","source":{source},"cpus":1,"memory_mib":2048,"disk_gib":20,"port":22200}}"#
        )
    }

    #[test]
    fn a_spec_is_read_and_its_defaults_are_the_safe_ones() {
        let spec = Spec::parse(&with("vm-1", r#"{"http":"https://a.example/x.qcow2"}"#));
        let spec = spec.expect("a spec");
        assert_eq!(
            spec.source,
            Source::Http("https://a.example/x.qcow2".into())
        );
        assert!(!spec.efi && !spec.emulate && !spec.tools);
        assert_eq!(spec.port, Some(22200));
    }

    #[test]
    fn a_port_may_be_left_out_and_is_never_zero() {
        let whole = with("vm-1", r#"{"http":"https://a.example/x"}"#);
        let without = whole.replace(r#","port":22200"#, "");
        assert_eq!(Spec::parse(&without).expect("a spec").port, None);
        assert!(Spec::parse(&whole.replace("22200", "0")).is_err());
    }

    #[test]
    fn a_name_or_an_address_that_could_be_an_option_is_refused() {
        for (name, source) in [
            ("vm,x=1", r#"{"http":"https://a.example/x"}"#),
            ("vm-1", r#"{"http":"file:///etc/shadow"}"#),
            ("vm-1", r#"{"registry":"dir:/run/secrets"}"#),
        ] {
            assert!(Spec::parse(&with(name, source)).is_err(), "{name} {source}");
        }
    }
}
