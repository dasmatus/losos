use super::*;

impl Sockets {
    /// A table with one listening socket per pair.
    pub(crate) fn of(rows: &[(&str, u32)]) -> Self {
        let mut made = Self::default();
        for (port, owner) in rows {
            made.0
                .entry(Port::parse(port).unwrap())
                .or_default()
                .push(*owner);
        }
        made
    }
}

#[test]
fn reads_listening_sockets_and_their_owners() {
    let mut found = Sockets::default();
    found.add(
        Protocol::Tcp,
        "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n\
         \x20  0: 00000000:1F90 00000000:0000 0A 00000000:00000000 00:00000000 00000000   990        0 1 1 0\n\
         \x20  1: 0100007F:0050 0100007F:9C40 01 00000000:00000000 00:00000000 00000000     0        0 2 1 0\n",
    );
    let web = Port::parse("tcp/8080").unwrap();
    assert!(found.has(web) && found.only(web, 990) && !found.only(web, 0));
    assert!(
        !found.has(Port::parse("tcp/80").unwrap()),
        "a connection is not a listener"
    );
    assert!(!found.has(Port::parse("udp/8080").unwrap()));
}

#[test]
fn a_port_two_users_share_is_nobodys() {
    let shared = Sockets::of(&[("udp/5353", 990), ("udp/5353", 0)]);
    assert!(!shared.only(Port::parse("udp/5353").unwrap(), 990));
}
