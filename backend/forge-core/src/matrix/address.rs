//! Matrix user ids and server names, and which addresses are other boxes.

use alloc::format;
use alloc::string::String;
use core::net::IpAddr;

/// The chat address of a person.
pub struct PersonId;

impl PersonId {
    /// `@eva:kitchenbox.local` → (`eva`, `kitchenbox.local`), or `None` when
    /// it is not a user ID of the shape Matrix allows.
    #[must_use]
    pub fn split(id: &str) -> Option<(&str, &str)> {
        let rest = id.strip_prefix('@')?;
        let (local, server) = rest.split_once(':')?;
        let local_ok = !local.is_empty()
            && local.len() <= 64
            && local
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "._=-/".contains(c));
        (local_ok && ServerName::is_ok(server) && id.len() <= 255).then_some((local, server))
    }

    /// The login of the account a person from another box gets here:
    /// `@eva:kitchenbox.local` → `eva@kitchenbox.local`.
    #[must_use]
    pub fn login(id: &str) -> Option<String> {
        let (local, server) = Self::split(id)?;
        Some(format!("{local}@{server}"))
    }
}

/// The name of a chat server.
pub struct ServerName;

impl ServerName {
    /// Whether it is a host name, an IPv4 address, or either with a port.
    #[must_use]
    pub fn is_ok(name: &str) -> bool {
        let (host, port) = match name.rsplit_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (name, None),
        };
        let port_ok = port.is_none_or(|text| text.parse::<u16>().is_ok_and(|port| port > 0));
        let host_ok = !host.is_empty()
            && host.len() <= 253
            && host.split('.').all(|label| {
                !label.is_empty()
                    && label.len() <= 63
                    && !label.starts_with('-')
                    && !label.ends_with('-')
                    && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            });
        host_ok && port_ok
    }

    /// Whether an address may be another box: not this one (loopback, the
    /// unspecified address) and not link-local or multicast.
    #[must_use]
    pub fn may_be_at(ip: IpAddr) -> bool {
        match ip {
            IpAddr::V4(v4) => {
                !(v4.is_loopback()
                    || v4.is_unspecified()
                    || v4.is_link_local()
                    || v4.is_multicast()
                    || v4.is_broadcast())
            }
            IpAddr::V6(v6) => {
                if let Some(v4) = v6.to_ipv4_mapped() {
                    return Self::may_be_at(IpAddr::V4(v4));
                }
                !(v6.is_loopback()
                    || v6.is_unspecified()
                    || v6.is_multicast()
                    || (v6.segments()[0] & 0xffc0) == 0xfe80)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Names;

    #[test]
    fn a_server_name_never_leads_back_into_this_box() {
        for ip in [
            "127.0.0.1",
            "0.0.0.0",
            "169.254.1.1",
            "::1",
            "fe80::1",
            "::ffff:127.0.0.1",
            "224.0.0.251",
        ] {
            assert!(!ServerName::may_be_at(ip.parse().unwrap()), "{ip}");
        }
        for ip in ["192.168.1.20", "10.0.0.5", "203.0.113.7", "fd00::5"] {
            assert!(ServerName::may_be_at(ip.parse().unwrap()), "{ip}");
        }
    }

    #[test]
    fn addresses_split_and_become_logins_no_box_account_can_have() {
        assert_eq!(
            PersonId::split("@eva:kitchenbox.local"),
            Some(("eva", "kitchenbox.local"))
        );
        assert_eq!(
            PersonId::login("@eva:kitchenbox.local").as_deref(),
            Some("eva@kitchenbox.local")
        );
        assert!(Names::owner("eva@kitchenbox.local").is_err());
        assert_eq!(
            PersonId::split("@eva:box.example:8448"),
            Some(("eva", "box.example:8448"))
        );
        for bad in [
            "eva:kitchenbox.local",
            "@:kitchenbox.local",
            "@Eva:kitchenbox.local",
            "@eva",
            "@eva:",
            "@eva:-bad.local",
            "@eva:box.local:99999",
            "@eva:box..local",
            "@e va:box.local",
        ] {
            assert_eq!(PersonId::split(bad), None, "{bad}");
        }
    }
}
