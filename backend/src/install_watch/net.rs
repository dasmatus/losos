//! The box's dynamic browser addresses, read from the running system. What
//! they look like is losos-installer-core's [`Address`].

use losos_installer_core::watch::Address;
use std::process::Command;

/// The address helpers for the install watcher.
pub struct Net;

impl Net {
    /// The box's hostname, from `/etc/hostname` with a fallback.
    #[must_use]
    pub fn local_hostname() -> String {
        Address::host_name(std::fs::read_to_string("/etc/hostname").ok().as_deref())
    }

    /// Every URL a browser on the LAN can use to watch the install.
    #[must_use]
    pub fn browser_urls(port: u16) -> Vec<String> {
        Self::browser_urls_for(&Self::local_hostname(), port)
    }

    /// Every URL for `host_name` and the machine's LAN `IPv4` addresses.
    #[must_use]
    pub fn browser_urls_for(host_name: &str, port: u16) -> Vec<String> {
        Address::browser_urls(host_name, &Self::lan_ipv4(), port)
    }

    fn lan_ipv4() -> Vec<String> {
        let Ok(output) = Command::new("ip")
            .args(["-4", "-o", "addr", "show", "scope", "global"])
            .output()
        else {
            return Vec::new();
        };
        if !output.status.success() {
            return Vec::new();
        }
        Address::lan_ipv4(&String::from_utf8_lossy(&output.stdout))
    }
}
