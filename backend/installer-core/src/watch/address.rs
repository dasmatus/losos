//! Where a browser on the LAN finds the install's page: the port, the host
//! name and the URLs made of them.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};

/// The addresses of the install's page.
pub struct Address;

impl Address {
    /// The port to serve on: the one `asked` for, else 80 on the installer
    /// medium. None when nothing is to be served: port 0, or no number.
    #[must_use]
    pub fn port(asked: Option<&str>, on_medium: bool) -> Option<u16> {
        asked
            .map_or_else(|| on_medium.then_some(80), |value| value.parse().ok())
            .filter(|port| *port != 0)
    }

    /// The host name in the text of `/etc/hostname`, with a fallback.
    #[must_use]
    pub fn host_name(text: Option<&str>) -> String {
        text.map(str::trim)
            .filter(|name| !name.is_empty())
            .unwrap_or("losos-installer")
            .to_owned()
    }

    /// Every URL for `host_name` over mDNS and for the `IPv4` addresses,
    /// each once.
    #[must_use]
    pub fn browser_urls(host_name: &str, addresses: &[String], port: u16) -> Vec<String> {
        let mut urls = vec![Self::url(&format!("{host_name}.local"), port)];
        for address in addresses {
            let url = Self::url(address, port);
            if !urls.contains(&url) {
                urls.push(url);
            }
        }
        urls
    }

    fn url(host: &str, port: u16) -> String {
        if port == 80 {
            format!("http://{host}")
        } else {
            format!("http://{host}:{port}")
        }
    }

    /// The addresses in what `ip -4 -o addr show scope global` prints,
    /// without loopback.
    #[must_use]
    pub fn lan_ipv4(printed: &str) -> Vec<String> {
        printed
            .lines()
            .filter_map(|line| {
                let mut fields = line.split_whitespace();
                fields.position(|field| field == "inet")?;
                let addr = fields.next()?;
                Some(addr.split('/').next().unwrap_or(addr).to_owned())
            })
            .filter(|address| !address.starts_with("127."))
            .collect()
    }
}

#[cfg(test)]
mod tests;
