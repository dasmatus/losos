//! The box's dynamic browser addresses: mDNS hostname and LAN `IPv4` addresses.

use std::process::Command;

/// The address helpers for the install watcher.
pub struct Net;

impl Net {
    /// The box's hostname, from `/etc/hostname` with a fallback.
    #[must_use]
    pub fn local_hostname() -> String {
        std::fs::read_to_string("/etc/hostname").map_or_else(
            |_| "losos-installer".to_owned(),
            |text| {
                let name = text.trim();
                if name.is_empty() {
                    "losos-installer".to_owned()
                } else {
                    name.to_owned()
                }
            },
        )
    }

    /// Every URL a browser on the LAN can use to watch the install.
    #[must_use]
    pub fn browser_urls(port: u16) -> Vec<String> {
        Self::browser_urls_for(&Self::local_hostname(), port)
    }

    /// Every URL for `host_name` and the machine's LAN `IPv4` addresses.
    #[must_use]
    pub fn browser_urls_for(host_name: &str, port: u16) -> Vec<String> {
        let mut urls = vec![Self::format_url(&format!("{host_name}.local"), port)];
        for ip in Self::lan_ipv4() {
            let url = Self::format_url(&ip, port);
            if !urls.contains(&url) {
                urls.push(url);
            }
        }
        urls
    }

    fn format_url(host: &str, port: u16) -> String {
        if port == 80 {
            format!("http://{host}")
        } else {
            format!("http://{host}:{port}")
        }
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
        let text = String::from_utf8_lossy(&output.stdout);
        text.lines()
            .filter_map(|line| {
                let mut fields = line.split_whitespace();
                fields.position(|field| field == "inet")?;
                let addr = fields.next()?;
                Some(addr.split('/').next().unwrap_or(addr).to_owned())
            })
            .filter(|ip| !ip.starts_with("127."))
            .collect()
    }
}
