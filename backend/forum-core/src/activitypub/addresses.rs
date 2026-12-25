use core::net::IpAddr;

/// Which addresses the box may reach for another server.
pub struct Addresses;

impl Addresses {
    /// Whether an address is one the box may call on a stranger's word: not
    /// loopback, the LAN, link-local, CGNAT, multicast or unspecified.
    #[must_use]
    pub fn public_ip(ip: IpAddr) -> bool {
        match ip {
            IpAddr::V4(v4) => {
                let octets = v4.octets();
                !(v4.is_loopback()
                    || v4.is_private()
                    || v4.is_link_local()
                    || v4.is_broadcast()
                    || v4.is_multicast()
                    || v4.is_unspecified()
                    || v4.is_documentation()
                    || octets[0] == 0
                    || (octets[0] == 100 && (64..128).contains(&octets[1]))
                    || (octets[0] == 198 && (octets[1] == 18 || octets[1] == 19))
                    || octets[0] >= 240)
            }
            IpAddr::V6(v6) => {
                if let Some(v4) = v6.to_ipv4_mapped() {
                    return Addresses::public_ip(IpAddr::V4(v4));
                }
                let parts = v6.segments();
                !(v6.is_loopback()
                    || v6.is_unspecified()
                    || v6.is_multicast()
                    || (parts[0] & 0xfe00) == 0xfc00
                    || (parts[0] & 0xffc0) == 0xfe80)
            }
        }
    }
}
