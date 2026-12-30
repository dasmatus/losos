use super::answer::Kind;
use super::*;
use std::net::{Ipv4Addr, Ipv6Addr};

fn name(out: &mut Vec<u8>, dotted: &str) {
    for label in dotted.split('.') {
        out.push(u8::try_from(label.len()).unwrap_or(u8::MAX));
        out.extend_from_slice(label.as_bytes());
    }
    out.push(0);
}

fn rr(out: &mut Vec<u8>, owner: &[u8], kind: Kind, data: &[u8]) {
    out.extend_from_slice(owner);
    out.extend_from_slice(&(kind as u16).to_be_bytes());
    out.extend_from_slice(&[0, 1, 0, 0, 0, 120]);
    out.extend_from_slice(&u16::try_from(data.len()).unwrap_or(u16::MAX).to_be_bytes());
    out.extend_from_slice(data);
}

/// PTR, SRV, TXT and A for `host` under `service`, the instance name
/// written once and pointed at after.
fn response(host: &str, service: &str) -> Vec<u8> {
    let mut out = vec![0, 0, 0x84, 0, 0, 0, 0, 4, 0, 0, 0, 0];
    let mut svc = Vec::new();
    name(&mut svc, service);
    let instance_at = out.len() + svc.len() + 10;
    let mut ptr = Vec::new();
    name(&mut ptr, &format!("{host}.{service}"));
    rr(&mut out, &svc, Kind::Pointer, &ptr);
    let [high, low] = u16::try_from(instance_at).unwrap_or(u16::MAX).to_be_bytes();
    let pointer = [0xC0 | high, low];
    let mut srv = vec![0, 0, 0, 0, 0, 80];
    name(&mut srv, &format!("{host}.local"));
    rr(&mut out, &pointer, Kind::Service, &srv);
    rr(
        &mut out,
        &pointer,
        Kind::Text,
        b"\x09txtvers=1\x0dversion=26.12",
    );
    let mut a = Vec::new();
    name(&mut a, &format!("{host}.local"));
    rr(&mut out, &a, Kind::Address, &[192, 168, 1, 20]);
    out
}

#[test]
fn the_query_asks_for_losos_by_unicast() {
    let q = query();
    assert_eq!(&q[4..6], &[0, 1]);
    assert!(q.windows(7).any(|w| w == b"\x06_losos"));
    assert_eq!(&q[q.len() - 4..], &[0, 12, 0x80, 0x01]);
    assert!(parse(&q).is_empty(), "a query is not an answer");
}

#[test]
fn an_announced_box_is_read_whole() {
    let found = parse(&response("MattBox", "_losos._tcp.local"));
    assert_eq!(
        found,
        [Found {
            name: "mattbox".into(),
            url: "https://mattbox.local".into(),
            version: Some("26.12".into()),
            addresses: vec![IpAddr::V4(Ipv4Addr::new(192, 168, 1, 20))],
        }]
    );
}

#[test]
fn other_services_are_not_boxes() {
    assert_eq!(
        parse(&response("gateway", "_losos-edge._tcp.local")),
        [] as [crate::discover::Found; 0]
    );
    assert_eq!(
        parse(&response("laptop", "_workstation._tcp.local")),
        [] as [crate::discover::Found; 0]
    );
}

#[test]
fn a_broken_packet_reads_as_nothing() {
    let whole = response("mattbox", "_losos._tcp.local");
    for cut in 0..whole.len() {
        let _ = parse(&whole[..cut]);
    }
    assert_eq!(
        parse(&whole[..whole.len() - 3]),
        [] as [crate::discover::Found; 0]
    );
    // A name that points at itself.
    let looped = [
        0, 0, 0x84, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0xC0, 12, 0, 12, 0, 1, 0, 0, 0, 0, 0, 0,
    ];
    assert_eq!(parse(&looped), [] as [crate::discover::Found; 0]);
}

#[test]
fn merging_keeps_one_entry_per_box() {
    let mut all = parse(&response("mattbox", "_losos._tcp.local"));
    let mut again = all.clone();
    again[0].version = None;
    again[0].addresses = vec![IpAddr::V6(Ipv6Addr::LOCALHOST)];
    merge(&mut all, again);
    merge(&mut all, parse(&response("abox", "_losos._tcp.local")));
    assert_eq!(
        all.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(),
        ["abox", "mattbox"]
    );
    assert_eq!(all[1].version.as_deref(), Some("26.12"));
    assert_eq!(all[1].addresses.len(), 2);
}
