use std::net::{Ipv4Addr, Ipv6Addr};

use losos_edge_path::plain_endpoint;
use tear_pbt::prelude::*;

fn pool(values: &[&'static str]) -> Gen<String> {
    let owned: Vec<String> = values.iter().map(|s| (*s).to_string()).collect();
    gen::constant_from(owned)
}

fn accepting_concrete() -> Vec<String> {
    [
        "gw.local:2333",
        "192.168.1.2:2333",
        "edge.example:1",
        "[fe80::1]:2333",
        "[::1]:65535",
        "a_b-c.d:80",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

fn rejecting_concrete() -> Vec<String> {
    let mut cases: Vec<String> = [
        "a:1:2",
        "::1:80",
        "fe80::1:2333",
        "a::1",
        "gw.local",
        "gw.local:0",
        "gw.local:65536",
        "gw.local:+80",
        "gw.local:-1",
        ":80",
        "gw local:2333",
        "gw.local:2333;rm",
        "[a:1]:2",
        "[]:80",
        "[1.2.3.4]:80",
        "[fe80::1:2333",
        "fe80::1]:2333",
        "",
    ]
    .into_iter()
    .map(str::to_string)
    .collect();
    for len in 254..=300 {
        cases.push(format!("{}:2333", "a".repeat(len)));
    }
    cases
}

fn port_gen() -> Gen<u16> {
    gen::u16_range(1..=65535)
}

fn ipv4_gen() -> Gen<String> {
    gen::u32_range(0..=u32::MAX).map(|n| Ipv4Addr::from(n).to_string())
}

fn ipv6_gen() -> Gen<String> {
    gen::u128_range(0..=u128::MAX).map(|n| Ipv6Addr::from(n).to_string())
}

fn hostname_gen() -> Gen<String> {
    let label = gen::tuple((
        gen::alphanumeric().min_len(1).max_len(8),
        pool(&["", "-", "_"]),
    ))
    .map(|(text, suffix)| format!("{text}{suffix}"));
    gen::vec(label, 1..=4).map(|labels| labels.join("."))
}

fn valid_endpoint_gen() -> Gen<String> {
    let hostname =
        gen::tuple((hostname_gen(), port_gen())).map(|(host, port)| format!("{host}:{port}"));
    let ipv4 = gen::tuple((ipv4_gen(), port_gen())).map(|(host, port)| format!("{host}:{port}"));
    let ipv6 = gen::tuple((ipv6_gen(), port_gen())).map(|(host, port)| format!("[{host}]:{port}"));
    gen::one_of([hostname, ipv4, ipv6])
}

fn invalid_port_gen() -> Gen<String> {
    gen::one_of([
        gen::constant(String::new()),
        gen::constant("0".to_string()),
        gen::constant("65536".to_string()),
        gen::constant("+80".to_string()),
        gen::constant("-1".to_string()),
        gen::constant("80;rm".to_string()),
        gen::u32_range(65536..=1_000_000).map(|port| port.to_string()),
    ])
}

fn malformed_endpoint_gen() -> Gen<String> {
    let bad_port = gen::tuple((
        gen::one_of([hostname_gen(), ipv4_gen()]),
        invalid_port_gen(),
    ))
    .map(|(host, port)| format!("{host}:{port}"));
    let alnum = || gen::alphanumeric().min_len(1).max_len(8);
    let bad_host = gen::one_of([
        gen::tuple((alnum(), port_gen())).map(|(host, port)| format!("{host} local:{port}")),
        gen::tuple((alnum(), port_gen())).map(|(host, port)| format!("{host};rm:{port}")),
        port_gen().map(|port| format!(":{port}")),
        gen::tuple((gen::usize_range(254..=300), port_gen()))
            .map(|(len, port)| format!("{}:{port}", "a".repeat(len))),
        gen::tuple((alnum(), port_gen())).map(|(host, port)| format!("[{host}]:{port}")),
        gen::tuple((ipv4_gen(), port_gen())).map(|(host, port)| format!("[{host}]:{port}")),
        gen::tuple((alnum(), port_gen())).map(|(host, port)| format!("[{host}:{port}")),
        gen::tuple((ipv6_gen(), port_gen())).map(|(host, port)| format!("{host}:{port}")),
        gen::tuple((alnum(), port_gen())).map(|(host, port)| format!("{host}]:{port}")),
    ]);
    let missing_port = gen::one_of([
        hostname_gen(),
        ipv4_gen(),
        ipv6_gen().map(|host| format!("[{host}]")),
    ]);
    gen::one_of([bad_port, bad_host, missing_port])
}

#[tear_pbt::test]
fn accepts_well_formed_endpoints() {
    let input = gen::tuple((gen::constant(accepting_concrete()), valid_endpoint_gen()));
    property(
        input,
        |_cx, (concrete, generated): (Vec<String>, String)| {
            for endpoint in &concrete {
                prop_assert!(plain_endpoint(endpoint), "well-formed rejected: {endpoint}");
            }
            prop_assert!(
                plain_endpoint(&generated),
                "generated valid rejected: {generated}"
            );
        },
    )
    .check();
}

#[tear_pbt::test]
fn rejects_malformed_endpoints() {
    let input = gen::tuple((
        gen::constant(rejecting_concrete()),
        malformed_endpoint_gen(),
    ));
    property(
        input,
        |_cx, (concrete, generated): (Vec<String>, String)| {
            for endpoint in &concrete {
                prop_assert!(!plain_endpoint(endpoint), "malformed accepted: {endpoint}");
            }
            prop_assert!(
                !plain_endpoint(&generated),
                "generated malformed accepted: {generated}"
            );
        },
    )
    .check();
}
