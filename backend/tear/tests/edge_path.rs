use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::panic::{catch_unwind, AssertUnwindSafe};

use losos_edge_path::{
    assemble_with, bracketed_host, candidates, choose_path, cluster_key, cluster_name, dns_label,
    host_of, on_own_network, parse_if_inet6, parse_proc_route, plain_endpoint, plain_http_url,
    private_v4, Advert, Bans, Chosen, Described, Edge, EdgePath, EdgeStatus, Gateway, Net,
    OfficialPeer, PathRule, Source, Tier, MAX_OFFICIALS,
};
use tear_pbt::prelude::*;

macro_rules! no_panic {
    ($name:literal, $body:expr) => {{
        let result = catch_unwind(AssertUnwindSafe(|| {
            let _ = $body;
        }));
        prop_assert!(result.is_ok(), $name);
    }};
}

macro_rules! checked {
    ($name:literal, $gen:expr, $body:expr) => {{
        let report = property($gen, $body).check();
        println!("TEAR_RUNS {} runs={}", $name, report.runs);
    }};
}

fn any_string() -> Gen<String> {
    gen::one_of([
        gen::string().max_len(32),
        gen::string().max_len(256),
        gen::string().max_len(4096).min_len(512),
        gen::constant_from(vec![
            String::new(),
            "[".to_string(),
            "]".to_string(),
            ":".to_string(),
            "::".to_string(),
            "[::1]".to_string(),
            "[fe80::1]:2333".to_string(),
            "http://[fe80::1]:2333/a".to_string(),
            "https://a/b".to_string(),
            "a\0b".to_string(),
            "é".to_string(),
            "中".to_string(),
            "🦀".to_string(),
            "-".to_string(),
            "a-".to_string(),
            "A".to_string(),
            "a_b".to_string(),
        ]),
    ])
}

fn pool(values: &[&'static str]) -> Gen<String> {
    let owned: Vec<String> = values.iter().map(|s| (*s).to_string()).collect();
    gen::constant_from(owned)
}

fn source_gen() -> Gen<Source> {
    gen::constant_from(vec![Source::Lan, Source::Configured])
}

fn tier_gen() -> Gen<Tier> {
    gen::constant_from(vec![Tier::Primary, Tier::Secondary, Tier::Tertiary])
}

fn gateway_gen() -> Gen<Gateway> {
    gen::constant_from(vec![
        Gateway::Trusted {
            owner: "o".to_string(),
            fingerprint: "f".to_string(),
            image: "i".to_string(),
            tls_key: String::new(),
        },
        Gateway::Refused {
            code: "c".to_string(),
            reason: "r".to_string(),
        },
        Gateway::Disabled {
            code: "c".to_string(),
            reason: "r".to_string(),
            since: 0,
        },
    ])
}

fn tunnel_pool() -> Gen<String> {
    pool(&["a:1", "a:2333", "b:1", "[fe80::1]:2333", "x:9", "a:1"])
}

fn cluster_pool() -> Gen<String> {
    pool(&["c0", "c1", "c2", "c0"])
}

fn member_pool() -> Gen<String> {
    pool(&["m0", "m1", "m2", "m0"])
}

fn official_cluster_pool() -> Gen<String> {
    pool(&["o0", "o1", "o0"])
}

fn url_pool() -> Gen<String> {
    pool(&[
        "http://a",
        "http://b",
        "http://c",
        "http://a/",
        "http://a",
        "http://b",
        "http://x.local",
        "https://a",
    ])
}

fn name_pool() -> Gen<String> {
    pool(&["a", "b", "c", "x", "gw.local", "a"])
}

fn opt(g: Gen<String>) -> Gen<Option<String>> {
    gen::option(g)
}

fn edge_gen() -> Gen<Edge> {
    let base = gen::tuple((
        name_pool(),
        url_pool(),
        source_gen(),
        gen::bool(),
        gen::option(gateway_gen()),
        gen::option(tunnel_pool()),
        gen::bool(),
        tier_gen(),
    ));
    let extra = gen::tuple((
        opt(cluster_pool()),
        opt(member_pool()),
        opt(official_cluster_pool()),
    ));
    gen::tuple((base, extra)).map(|(a, b)| {
        let (name, url, source, official, gateway, tunnel, on_network, tier) = a;
        let (cluster, member, official_cluster) = b;
        Edge::build()
            .name(name)
            .url(url)
            .source(source)
            .official(official)
            .gateway(gateway)
            .tunnel(tunnel)
            .on_network(on_network)
            .tier(tier)
            .cluster(cluster)
            .member(member)
            .official_cluster(official_cluster)
            .latency_ms(None)
            .version(None)
            .done()
    })
}

fn arbitrary_edge_gen() -> Gen<Edge> {
    let base = gen::tuple((
        any_string(),
        any_string(),
        source_gen(),
        gen::bool(),
        gen::option(gateway_gen()),
        gen::option(any_string()),
        gen::bool(),
        tier_gen(),
    ));
    let extra = gen::tuple((
        gen::option(any_string()),
        gen::option(any_string()),
        gen::option(any_string()),
    ));
    gen::tuple((base, extra)).map(|(a, b)| {
        let (name, url, source, official, gateway, tunnel, on_network, tier) = a;
        let (cluster, member, official_cluster) = b;
        Edge::build()
            .name(name)
            .url(url)
            .source(source)
            .official(official)
            .gateway(gateway)
            .tunnel(tunnel)
            .on_network(on_network)
            .tier(tier)
            .cluster(cluster)
            .member(member)
            .official_cluster(official_cluster)
            .latency_ms(None)
            .version(None)
            .done()
    })
}

fn blank_edge() -> Edge {
    Edge::build()
        .name("gw".to_string())
        .url("http://gw.local".to_string())
        .source(Source::Lan)
        .official(false)
        .gateway(None)
        .tunnel(Some("gw.local:2333".to_string()))
        .on_network(false)
        .tier(Tier::Secondary)
        .cluster(None)
        .member(None)
        .official_cluster(None)
        .latency_ms(None)
        .version(None)
        .done()
}

fn edge_path_gen() -> Gen<EdgePath> {
    let base = gen::tuple((
        name_pool(),
        url_pool(),
        source_gen(),
        tunnel_pool(),
        tier_gen(),
    ));
    let extra = gen::tuple((
        opt(cluster_pool()),
        opt(member_pool()),
        opt(official_cluster_pool()),
    ));
    gen::tuple((base, extra)).map(|(a, b)| {
        let (name, url, source, tunnel, tier) = a;
        let (cluster, member, official_cluster) = b;
        EdgePath::build()
            .name(name)
            .url(url)
            .source(source)
            .tunnel(tunnel)
            .tier(tier)
            .cluster(cluster)
            .member(member)
            .official_cluster(official_cluster)
            .done()
    })
}

fn bans_gen() -> Gen<Bans> {
    gen::tuple((gen::vec(url_pool(), 0..=4), gen::vec(cluster_pool(), 0..=3)))
        .map(|(edges, clusters)| Bans::new(edges, clusters))
}

#[derive(Clone, Debug, Default)]
struct RuleGen {
    member_of: Option<String>,
    current: Option<String>,
    hold: Option<EdgePath>,
    seed: String,
    bans: Option<Bans>,
}

fn rule_gen() -> Gen<RuleGen> {
    gen::tuple((
        opt(cluster_pool()),
        opt(url_pool()),
        gen::option(edge_path_gen()),
        pool(&["box0", "box1", "x", "y", "a"]),
        gen::option(bans_gen()),
    ))
    .map(|(member_of, current, hold, seed, bans)| RuleGen {
        member_of,
        current,
        hold,
        seed,
        bans,
    })
}

fn rule_ref(r: &RuleGen) -> PathRule<'_> {
    PathRule::build()
        .member_of(r.member_of.as_deref())
        .current(r.current.as_deref())
        .hold(r.hold.as_ref())
        .seed(&r.seed)
        .bans(r.bans.as_ref())
        .done()
}

fn unique_by_url(edges: Vec<Edge>) -> Vec<Edge> {
    let mut seen = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    for e in edges {
        if seen.insert(e.url().clone()) {
            out.push(e);
        }
    }
    out
}

fn shuffled<T: Clone>(mut v: Vec<T>, mut state: u64) -> Vec<T> {
    for i in (1..v.len()).rev() {
        state = state
            .wrapping_mul(6_364_136_223)
            .wrapping_add(1_442_695_040_888_963_407);
        let j = usize::try_from(state % (i as u64 + 1)).unwrap();
        v.swap(i, j);
    }
    v
}

fn advert_gen() -> Gen<Advert> {
    let base = gen::tuple((
        name_pool(),
        pool(&["a", "a.local", "b", "gw"]),
        pool(&["127.0.0.1", "192.168.1.2", "10.0.0.3", "fe80::1", "a"]),
        gen::u16_range(1..=8),
    ));
    let rec = gen::tuple((
        gen::option(pool(&[
            "http://a",
            "http://a/",
            "http://a///",
            "http://b",
            "https://c",
            "javascript:x",
            "file://x",
            "http://a/",
        ])),
        gen::option(pool(&[
            "a:1",
            "a:2333",
            "b:1",
            "[fe80::1]:2333",
            "a:0",
            "a:x",
            "a",
            "a:1",
        ])),
    ));
    gen::tuple((base, rec)).map(|(a, b)| {
        let (name, host, address, port) = a;
        let (url, tunnel) = b;
        Advert::build()
            .name(name)
            .host(host)
            .address(address)
            .port(port)
            .url(url)
            .tunnel(tunnel)
            .done()
    })
}

fn v4_mask(len: u8) -> u32 {
    if len == 0 {
        0
    } else {
        u32::MAX.checked_shl(32 - u32::from(len)).unwrap_or(0)
    }
}

fn proc_route_line(addr: u32, len: u8) -> (String, u32) {
    let mask = v4_mask(len);
    let network = addr & mask;
    let printed_dest = network.to_be();
    let printed_mask = mask.to_be();
    let line =
        format!("eth0\t{printed_dest:08X}\t00000000\t0001\t0\t0\t0\t{printed_mask:08X}\t0\t0\t0");
    (line, network)
}

fn net_gen() -> Gen<Net> {
    let v4 = gen::tuple((gen::u32_range(0..=u32::MAX), gen::u32_range(0..=32)))
        .map(|(a, len)| Net::new(IpAddr::V4(Ipv4Addr::from(a)), u8::try_from(len).unwrap()));
    let v6 = gen::tuple((gen::u128_range(0..=u128::MAX), gen::u32_range(0..=128)))
        .map(|(a, len)| Net::new(IpAddr::V6(Ipv6Addr::from(a)), u8::try_from(len).unwrap()));
    gen::one_of([v4, v6])
}

fn ip_gen() -> Gen<IpAddr> {
    gen::one_of([
        gen::u32_range(0..=u32::MAX).map(|a| IpAddr::V4(Ipv4Addr::from(a))),
        gen::u128_range(0..=u128::MAX).map(|a| IpAddr::V6(Ipv6Addr::from(a))),
    ])
}

fn private_v4_gen() -> Gen<Ipv4Addr> {
    gen::one_of([
        gen::u32_range(0..=0x00FF_FFFF).map(|n| {
            Ipv4Addr::new(
                10,
                ((n >> 16) & 255) as u8,
                ((n >> 8) & 255) as u8,
                (n & 255) as u8,
            )
        }),
        gen::u32_range(0..=0x000F_FFFF).map(|n| {
            Ipv4Addr::new(
                172,
                16 + ((n >> 16) & 15) as u8,
                ((n >> 8) & 255) as u8,
                (n & 255) as u8,
            )
        }),
        gen::u32_range(0..=0x00FF_FFFF)
            .map(|n| Ipv4Addr::new(192, 168, ((n >> 8) & 255) as u8, (n & 255) as u8)),
        gen::u32_range(0..=0x00FF_FFFF)
            .map(|n| Ipv4Addr::new(169, 254, ((n >> 8) & 255) as u8, (n & 255) as u8)),
    ])
}

#[tear_pbt::test]
fn parse_described_never_panics() {
    checked!(
        "parse_described_never_panics",
        any_string(),
        |_cx, s: String| no_panic!(
            "parse_described no panic for arbitrary strings",
            Described::parse_described(&s)
        )
    );
}

#[tear_pbt::test]
fn dns_label_never_panics() {
    checked!(
        "dns_label_never_panics",
        any_string(),
        |_cx, s: String| no_panic!("dns_label no panic for arbitrary strings", dns_label(&s))
    );
}

#[tear_pbt::test]
fn cluster_name_never_panics() {
    checked!(
        "cluster_name_never_panics",
        any_string(),
        |_cx, s: String| no_panic!(
            "cluster_name no panic for arbitrary strings",
            cluster_name(&s)
        )
    );
}

#[tear_pbt::test]
fn plain_http_url_never_panics() {
    checked!(
        "plain_http_url_never_panics",
        any_string(),
        |_cx, s: String| no_panic!(
            "plain_http_url no panic for arbitrary strings",
            plain_http_url(&s)
        )
    );
}

#[tear_pbt::test]
fn plain_endpoint_never_panics() {
    checked!(
        "plain_endpoint_never_panics",
        any_string(),
        |_cx, s: String| no_panic!(
            "plain_endpoint no panic for arbitrary strings",
            plain_endpoint(&s)
        )
    );
}

#[tear_pbt::test]
fn bracketed_host_never_panics() {
    checked!(
        "bracketed_host_never_panics",
        any_string(),
        |_cx, s: String| no_panic!(
            "bracketed_host no panic for arbitrary strings",
            bracketed_host(&s)
        )
    );
}

#[tear_pbt::test]
fn host_of_never_panics() {
    checked!(
        "host_of_never_panics",
        any_string(),
        |_cx, s: String| no_panic!("host_of no panic for arbitrary strings", host_of(&s))
    );
}

#[tear_pbt::test]
fn parse_proc_route_never_panics() {
    checked!(
        "parse_proc_route_never_panics",
        any_string(),
        |_cx, s: String| no_panic!(
            "parse_proc_route no panic for arbitrary strings",
            parse_proc_route(&s)
        )
    );
}

#[tear_pbt::test]
fn parse_if_inet6_never_panics() {
    checked!(
        "parse_if_inet6_never_panics",
        any_string(),
        |_cx, s: String| no_panic!(
            "parse_if_inet6 no panic for arbitrary strings",
            parse_if_inet6(&s)
        )
    );
}

#[tear_pbt::test]
fn no_panic_tests_include_very_long_and_weird_strings() {
    let weird = vec![
        "[".repeat(10_000),
        ":".repeat(10_000),
        "é".repeat(10_000),
        "[::1]:".repeat(1_000),
    ];
    for s in weird {
        no_panic!(
            "parse_described no panic very long weird",
            Described::parse_described(&s)
        );
        no_panic!("dns_label no panic very long weird", dns_label(&s));
        no_panic!("cluster_name no panic very long weird", cluster_name(&s));
        no_panic!(
            "plain_http_url no panic very long weird",
            plain_http_url(&s)
        );
        no_panic!(
            "plain_endpoint no panic very long weird",
            plain_endpoint(&s)
        );
        no_panic!(
            "bracketed_host no panic very long weird",
            bracketed_host(&s)
        );
        no_panic!("host_of no panic very long weird", host_of(&s));
        no_panic!(
            "parse_proc_route no panic very long weird",
            parse_proc_route(&s)
        );
        no_panic!(
            "parse_if_inet6 no panic very long weird",
            parse_if_inet6(&s)
        );
    }
}

#[tear_pbt::test]
fn parse_described_outputs_respect_documented_shape() {
    checked!(
        "parse_described_outputs_respect_documented_shape",
        any_string(),
        |_cx, body: String| {
            if let Some(d) = Described::parse_described(&body) {
                if let Some(c) = d.cluster() {
                    prop_assert!(dns_label(c), "parse_described cluster is dns label");
                }
                if let Some(m) = d.member() {
                    prop_assert!(dns_label(m), "parse_described member is dns label");
                }
                if let Some(o) = d.official_cluster() {
                    prop_assert!(
                        dns_label(o),
                        "parse_described official cluster is dns label"
                    );
                }
                prop_assert!(
                    d.officials().len() <= MAX_OFFICIALS,
                    "parse_described officials capped at max"
                );
                for p in d.officials() {
                    prop_assert!(
                        dns_label(p.cluster()),
                        "parse_described official peer cluster is dns label"
                    );
                    prop_assert!(
                        plain_http_url(p.url()),
                        "parse_described official peer url is plain http url"
                    );
                    prop_assert!(
                        !p.url().ends_with('/'),
                        "parse_described official peer url has no trailing slash"
                    );
                    prop_assert!(
                        plain_endpoint(p.tunnel()),
                        "parse_described official peer tunnel is plain endpoint"
                    );
                }
            }
        }
    );
}

#[tear_pbt::test]
fn dns_label_accepts_generated_valid_labels() {
    let valid = pool(&[
        "a", "b", "a1", "a-b", "x-y", "abc123", "a-b-c", "a0", "x-y-z", "gw",
    ]);
    checked!(
        "dns_label_accepts_generated_valid_labels",
        valid,
        |_cx, s: String| prop_assert!(dns_label(&s), "dns_label accepts generated valid label")
    );
}

#[tear_pbt::test]
fn dns_label_rejects_documented_invalid_labels() {
    let invalid = pool(&[
        "", "-a", "a-", "-", "A", "a_b", "a.b", "a:b", "a[b", "a b", "é",
    ]);
    checked!(
        "dns_label_rejects_documented_invalid_labels",
        invalid,
        |_cx, s: String| prop_assert!(!dns_label(&s), "dns_label rejects generated invalid label")
    );
}

#[tear_pbt::test]
fn cluster_name_accepts_documented_shapes() {
    let valid = pool(&[
        "a",
        "a-b",
        "a.b",
        "a1",
        "a:b",
        "a[1]",
        "[fe80::1]",
        "gw.local",
        "a]b[",
    ]);
    checked!(
        "cluster_name_accepts_documented_shapes",
        valid,
        |_cx, s: String| prop_assert!(
            cluster_name(&s),
            "cluster_name accepts generated valid name"
        )
    );
}

#[tear_pbt::test]
fn cluster_key_without_cluster_uses_bracketed_host_that_cluster_name_accepts() {
    let urls = pool(&[
        "http://gw.local",
        "http://a",
        "http://a:80",
        "http://[fe80::1]",
        "http://[fe80::1]:2333",
        "http://[fe80::1]:2333/path",
    ]);
    checked!(
        "cluster_key_without_cluster_uses_bracketed_host_that_cluster_name_accepts",
        urls,
        |_cx, url: String| {
            let mut e = blank_edge();
            e.set_url(url);
            e.set_cluster(None);
            let key = cluster_key(&e);
            prop_assert!(
                cluster_name(&key),
                "cluster_key output accepted by cluster_name"
            );
        }
    );
}

#[tear_pbt::test]
fn plain_http_url_accepts_generated_plain_urls() {
    let urls = pool(&[
        "http://a",
        "http://a/",
        "http://a:8080",
        "http://a:8080/path",
        "http://[fe80::1]",
        "http://[fe80::1]:2333",
        "http://[fe80::1]:2333/a",
        "http://a.b-c_d",
        "http://a%20",
        "https://a",
        "https://a/b/c",
    ]);
    checked!(
        "plain_http_url_accepts_generated_plain_urls",
        urls,
        |_cx, s: String| prop_assert!(
            plain_http_url(&s),
            "plain_http_url accepts generated plain url"
        )
    );
}

#[tear_pbt::test]
fn plain_http_url_rejects_documented_schemes_and_garbage() {
    let urls = pool(&[
        "",
        "a",
        "http://",
        "https://",
        "javascript:x",
        "javascript://a",
        "file://a",
        "file:///etc/passwd",
        "ftp://a",
        "http://a b",
        "http://a\\b",
        "http://a?b",
        "http://a#b",
        "http://a,b",
    ]);
    checked!(
        "plain_http_url_rejects_documented_schemes_and_garbage",
        urls,
        |_cx, s: String| prop_assert!(
            !plain_http_url(&s),
            "plain_http_url rejects generated non-plain url"
        )
    );
}

#[tear_pbt::test]
fn plain_endpoint_accepts_generated_endpoints() {
    let endpoints = pool(&[
        "a:1",
        "a:2333",
        "a-b:1",
        "a.b:1",
        "a_b:1",
        "127.0.0.1:80",
        "[fe80::1]:2333",
        "[::1]:1",
        "a:65535",
    ]);
    checked!(
        "plain_endpoint_accepts_generated_endpoints",
        endpoints,
        |_cx, s: String| prop_assert!(
            plain_endpoint(&s),
            "plain_endpoint accepts generated valid endpoint"
        )
    );
}

#[tear_pbt::test]
fn plain_endpoint_rejects_documented_invalid_endpoints() {
    let endpoints = pool(&[
        "",
        "a",
        "a:",
        "a:0",
        "a:x",
        "a:65536",
        "a:-1",
        "a:1 ",
        "a :1",
        "a:1x",
        "[fe80::1]:1:2",
        "[fe80::1]",
        "[fe80::1]:0",
        "a b:1",
        "a/b:1",
    ]);
    checked!(
        "plain_endpoint_rejects_documented_invalid_endpoints",
        endpoints,
        |_cx, s: String| prop_assert!(
            !plain_endpoint(&s),
            "plain_endpoint rejects generated invalid endpoint"
        )
    );
}

#[tear_pbt::test]
fn host_of_generated_v6_urls_returns_generated_host_and_roundtrips() {
    let scheme = pool(&["http", "https"]);
    let host_and_port = gen::tuple((
        scheme,
        gen::u128_range(0..=u128::MAX),
        gen::u16_range(1..=65535),
        pool(&["a", "a/b", "x/y/z", ""]),
    ));
    checked!(
        "host_of_generated_v6_urls_returns_generated_host_and_roundtrips",
        host_and_port,
        |_cx, (scheme, raw, port, path): (String, u128, u16, String)| {
            let v6 = Ipv6Addr::from(raw).to_string();
            let bracketed = format!("[{v6}]");
            let suffix = if path.is_empty() {
                String::new()
            } else {
                format!("/{path}")
            };
            let url = format!("{scheme}://{bracketed}:{port}{suffix}");
            let port_string = port.to_string();
            prop_assert_eq!(
                host_of(&url),
                format!("{bracketed}:{port_string}"),
                "host_of generated v6 returns generated host and port"
            );
            prop_assert_eq!(
                bracketed_host(&url),
                bracketed,
                "bracketed_host generated v6 strips port keeps brackets"
            );
            let rebuilt = format!("{scheme}://{}:{port}{suffix}", bracketed_host(&url));
            prop_assert_eq!(
                bracketed_host(&rebuilt),
                bracketed_host(&url),
                "bracketed_host host_of v6 round trip"
            );
            prop_assert_eq!(
                host_of(&rebuilt),
                host_of(&url),
                "host_of bracketed_host v6 round trip"
            );
        }
    );
}

#[tear_pbt::test]
fn host_of_generated_v4_urls_returns_generated_host() {
    let generated = gen::tuple((
        pool(&["http", "https"]),
        gen::u32_range(0..=u32::MAX),
        gen::u16_range(1..=65535),
        pool(&["a", "a/b", "x/y", ""]),
    ));
    checked!(
        "host_of_generated_v4_urls_returns_generated_host",
        generated,
        |_cx, (scheme, raw, port, path): (String, u32, u16, String)| {
            let v4 = Ipv4Addr::from(raw).to_string();
            let suffix = if path.is_empty() {
                String::new()
            } else {
                format!("/{path}")
            };
            let with_port = format!("{scheme}://{v4}:{port}{suffix}");
            prop_assert_eq!(
                host_of(&with_port),
                format!("{v4}:{port}"),
                "host_of generated v4 returns generated host and port"
            );
            prop_assert_eq!(
                bracketed_host(&with_port),
                v4,
                "bracketed_host generated v4 strips port"
            );
        }
    );
}

#[tear_pbt::test]
fn host_of_generated_names_returns_generated_name() {
    let generated = gen::tuple((
        pool(&["http", "https"]),
        pool(&["a", "b", "gw.local", "x-y", "a1"]),
        pool(&["a", "a/b", "x/y", ""]),
    ));
    checked!(
        "host_of_generated_names_returns_generated_name",
        generated,
        |_cx, (scheme, name, path): (String, String, String)| {
            let suffix = if path.is_empty() {
                String::new()
            } else {
                format!("/{path}")
            };
            let url = format!("{scheme}://{name}{suffix}");
            prop_assert_eq!(
                host_of(&url),
                name,
                "host_of generated name returns generated name"
            );
        }
    );
}

#[tear_pbt::test]
fn host_of_generated_names_with_ports_returns_generated_hostport() {
    let generated = gen::tuple((
        pool(&["http", "https"]),
        pool(&["a", "b", "gw.local", "x-y", "a1"]),
        gen::u16_range(1..=65535),
    ));
    checked!(
        "host_of_generated_names_with_ports_returns_generated_hostport",
        generated,
        |_cx, (scheme, name, port): (String, String, u16)| {
            let url = format!("{scheme}://{name}:{port}/x");
            prop_assert_eq!(
                host_of(&url),
                format!("{name}:{port}"),
                "host_of generated name port returns generated host port"
            );
        }
    );
}

#[tear_pbt::test]
fn parse_proc_route_generated_v4_lines_match_std_net_and_contains() {
    let generated = gen::tuple((
        gen::u32_range(0..=u32::MAX),
        gen::u32_range(1..=32).map(|n| u8::try_from(n).unwrap()),
    ));
    checked!(
        "parse_proc_route_generated_v4_lines_match_std_net_and_contains",
        generated,
        |_cx, (addr, len): (u32, u8)| {
            let (line, network) = proc_route_line(addr, len);
            let text = format!(
                "Iface\tDestination\tGateway\tFlags\tRefCnt\tUse\tMetric\tMask\tMTU\tWindow\tIRTT\n{line}"
            );
            let parsed = parse_proc_route(&text);
            prop_assert_eq!(parsed.len(), 1, "parse_proc_route emits one valid line");
            let net = parsed[0];
            prop_assert_eq!(
                net.addr(),
                IpAddr::V4(Ipv4Addr::from(network)),
                "parse_proc_route destination matches std net ipv4"
            );
            prop_assert_eq!(net.bits(), len, "parse_proc_route prefix length from mask");
            prop_assert!(
                net.contains(IpAddr::V4(Ipv4Addr::from(network))),
                "Net contains network base address"
            );
            prop_assert!(
                net.contains(IpAddr::V4(Ipv4Addr::from(addr))),
                "Net contains generated address inside prefix"
            );
            prop_assert!(
                !net.contains(IpAddr::V6(Ipv6Addr::from(1u128))),
                "Net v4 rejects v6 address"
            );
        }
    );
}

#[tear_pbt::test]
fn parse_if_inet6_generated_lines_match_std_net_and_contains() {
    let generated = gen::tuple((
        gen::u128_range(0..=u128::MAX),
        gen::u32_range(1..=128).map(|n| u8::try_from(n).unwrap()),
    ));
    checked!(
        "parse_if_inet6_generated_lines_match_std_net_and_contains",
        generated,
        |_cx, (addr, len): (u128, u8)| {
            let printed_addr = format!("{addr:032x}");
            let printed_len = format!("{len:02x}");
            let line = format!("{printed_addr} 01 {printed_len} 00 80 eth0");
            let parsed = parse_if_inet6(&line);
            prop_assert_eq!(parsed.len(), 1, "parse_if_inet6 emits one valid line");
            let net = parsed[0];
            prop_assert_eq!(
                net.addr(),
                IpAddr::V6(Ipv6Addr::from(addr)),
                "parse_if_inet6 address matches std net ipv6"
            );
            prop_assert_eq!(net.bits(), len, "parse_if_inet6 prefix length");
            prop_assert!(
                net.contains(IpAddr::V6(Ipv6Addr::from(addr))),
                "Net v6 contains generated base address"
            );
            prop_assert!(
                !net.contains(IpAddr::V4(Ipv4Addr::from(1u32))),
                "Net v6 rejects v4 address"
            );
        }
    );
}

#[tear_pbt::test]
fn net_contains_respects_length_limits_and_base_address() {
    let generated = gen::tuple((gen::u32_range(0..=u32::MAX), gen::u32_range(0..=40)));
    checked!(
        "net_contains_respects_length_limits_and_base_address",
        generated,
        |_cx, (raw, len): (u32, u32)| {
            let ip = IpAddr::V4(Ipv4Addr::from(raw));
            let net = Net::new(ip, u8::try_from(len).unwrap());
            if len <= 32 {
                prop_assert!(net.contains(ip), "Net v4 contains base when len in range");
            } else {
                prop_assert!(!net.contains(ip), "Net v4 rejects len above 32");
            }
        }
    );
}

#[tear_pbt::test]
fn private_v4_contract_known_cases() {
    prop_assert!(
        private_v4(Ipv4Addr::new(10, 0, 0, 1)),
        "private_v4 accepts rfc1918 10"
    );
    prop_assert!(
        private_v4(Ipv4Addr::new(172, 16, 0, 1)),
        "private_v4 accepts rfc1918 172"
    );
    prop_assert!(
        private_v4(Ipv4Addr::new(192, 168, 0, 1)),
        "private_v4 accepts rfc1918 192"
    );
    prop_assert!(
        private_v4(Ipv4Addr::new(169, 254, 0, 1)),
        "private_v4 accepts link local"
    );
    prop_assert!(
        !private_v4(Ipv4Addr::new(8, 8, 8, 8)),
        "private_v4 rejects public"
    );
    prop_assert!(
        !private_v4(Ipv4Addr::new(100, 64, 0, 1)),
        "private_v4 rejects cgnat not promised"
    );
    prop_assert!(
        !private_v4(Ipv4Addr::LOCALHOST),
        "private_v4 rejects loopback not promised"
    );
}

#[tear_pbt::test]
fn on_own_network_matches_containment_and_private_for_full_v4_prefix() {
    checked!(
        "on_own_network_matches_containment_and_private_for_full_v4_prefix",
        gen::u32_range(0..=u32::MAX),
        |_cx, raw: u32| {
            let ip = Ipv4Addr::from(raw);
            let addr = IpAddr::V4(ip);
            let net = Net::new(addr, 32);
            prop_assert_eq!(
                on_own_network(&[addr], &[net]),
                private_v4(ip),
                "on_own_network v4 full prefix tracks private_v4 when contained"
            );
        }
    );
}

#[tear_pbt::test]
fn on_own_network_matches_containment_for_full_v6_prefix() {
    checked!(
        "on_own_network_matches_containment_for_full_v6_prefix",
        gen::u128_range(0..=u128::MAX),
        |_cx, raw: u128| {
            let addr = IpAddr::V6(Ipv6Addr::from(raw));
            let net = Net::new(addr, 128);
            prop_assert!(
                on_own_network(&[addr], &[net]),
                "on_own_network v6 full prefix true when contained"
            );
        }
    );
}

#[tear_pbt::test]
fn on_own_network_structural_contract() {
    let addr = IpAddr::V4(Ipv4Addr::new(192, 168, 1, 4));
    let net = Net::new(addr, 24);
    prop_assert!(
        !on_own_network(&[], &[net]),
        "on_own_network empty addrs false"
    );
    prop_assert!(
        on_own_network(&[addr], &[net]),
        "on_own_network private contained true"
    );
    prop_assert!(
        !on_own_network(&[addr, IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8))], &[net]),
        "on_own_network every address required"
    );
    prop_assert!(
        !on_own_network(&[addr], &[]),
        "on_own_network containing net required"
    );
}

#[tear_pbt::test]
fn on_own_network_generated_private_v4_with_generated_containing_net() {
    checked!(
        "on_own_network_generated_private_v4_with_generated_containing_net",
        private_v4_gen(),
        |_cx, ip: Ipv4Addr| {
            let addr = IpAddr::V4(ip);
            let net = Net::new(addr, 32);
            prop_assert!(private_v4(ip), "generated private v4 satisfies private_v4");
            prop_assert!(
                on_own_network(&[addr], &[net]),
                "on_own_network generated private v4 contained"
            );
        }
    );
}

#[tear_pbt::test]
fn choose_path_result_is_an_input_edge() {
    let generated = gen::tuple((gen::vec(edge_gen(), 0..=8), rule_gen()));
    checked!(
        "choose_path_result_is_an_input_edge",
        generated,
        |_cx, (edges, mut owned): (Vec<Edge>, RuleGen)| {
            owned.hold = None;
            let rule = rule_ref(&owned);
            let chosen = choose_path(&edges, &rule);
            if let Some(p) = chosen.path() {
                prop_assert!(
                    edges.iter().any(|e| EdgePath::of(e) == *p),
                    "choose_path result if any is one of input edges"
                );
            }
        }
    );
}

#[tear_pbt::test]
#[ignore = "known bug: choose_path picks the first of two edges sharing a URL (#1252)"]
fn choose_path_order_independence() {
    let generated = gen::tuple((
        gen::vec(edge_gen(), 0..=8),
        rule_gen(),
        gen::u64_range(0..=1000),
    ));
    checked!("choose_path_order_independence", generated, |_cx,
                                                           (
        edges,
        owned,
        shuffle_key,
    ): (
        Vec<Edge>,
        RuleGen,
        u64
    )| {
        let rule = rule_ref(&owned);
        let first = choose_path(&edges, &rule);
        let mut shuffled_edges = shuffled(edges.clone(), shuffle_key);
        let shuffled_answer = choose_path(&shuffled_edges, &rule);
        prop_assert_eq!(
            first,
            shuffled_answer,
            "choose_path order independence shuffled compare"
        );
        shuffled_edges.reverse();
        let reversed_answer = choose_path(&shuffled_edges, &rule);
        prop_assert_eq!(
            reversed_answer,
            choose_path(&edges, &rule),
            "choose_path order independence reversed compare"
        );
    });
}

#[tear_pbt::test]
#[ignore = "known bug: choose_path order independence is not limited to duplicate URLs (#1252)"]
fn choose_path_order_independence_for_unique_registrar_urls() {
    let generated = gen::tuple((
        gen::vec(edge_gen(), 0..=8),
        rule_gen(),
        gen::u64_range(0..=1000),
    ));
    checked!(
        "choose_path_order_independence_for_unique_registrar_urls",
        generated,
        |_cx, (edges, owned, shuffle_key): (Vec<Edge>, RuleGen, u64)| {
            let edges = unique_by_url(edges);
            let rule = rule_ref(&owned);
            let first = choose_path(&edges, &rule);
            let shuffled_edges = shuffled(edges.clone(), shuffle_key);
            prop_assert_eq!(
                first,
                choose_path(&shuffled_edges, &rule),
                "choose_path shuffle order independence unique registrar urls"
            );
            let mut reversed = shuffled_edges;
            reversed.reverse();
            prop_assert_eq!(
                first,
                choose_path(&reversed, &rule),
                "choose_path reverse order independence unique registrar urls"
            );
        }
    );
}

#[tear_pbt::test]
fn choose_path_banned_edge_never_chosen() {
    let generated = gen::tuple((gen::vec(edge_gen(), 0..=8), rule_gen()));
    checked!(
        "choose_path_banned_edge_never_chosen",
        generated,
        |_cx, (edges, owned): (Vec<Edge>, RuleGen)| {
            let bans = owned.bans.clone().unwrap_or_default();
            let rule = rule_ref(&owned);
            let chosen = choose_path(&edges, &rule);
            if let Some(p) = chosen.path() {
                prop_assert!(
                    !bans.banned(p.url(), p.official_cluster().as_deref()),
                    "choose_path banned edge never chosen"
                );
                prop_assert!(
                    !bans.banned(p.url(), None),
                    "choose_path banned edge url never chosen"
                );
            }
        }
    );
}

#[tear_pbt::test]
fn choose_path_every_input_edge_banned_yields_no_path() {
    checked!(
        "choose_path_every_input_edge_banned_yields_no_path",
        gen::vec(edge_gen(), 0..=8),
        |_cx, edges: Vec<Edge>| {
            let mut owned = RuleGen::default();
            let bans = Bans::new(edges.iter().map(|e| e.url().clone()).collect(), Vec::new());
            owned.bans = Some(bans);
            let rule = rule_ref(&owned);
            let chosen = choose_path(&edges, &rule);
            prop_assert!(
                chosen.path().is_none(),
                "choose_path all input edges banned yields no path"
            );
        }
    );
}

#[tear_pbt::test]
fn choose_path_banned_cluster_never_chosen() {
    checked!(
        "choose_path_banned_cluster_never_chosen",
        gen::vec(edge_gen(), 0..=8),
        |_cx, mut edges: Vec<Edge>| {
            for e in &mut edges {
                e.set_tier(Tier::Tertiary);
                e.set_official(true);
                e.set_official_cluster(Some("o0".to_string()));
                e.set_tunnel(Some("a:1".to_string()));
            }
            let owned = RuleGen {
                bans: Some(Bans::new(Vec::new(), vec!["o0".to_string()])),
                ..RuleGen::default()
            };
            let rule = rule_ref(&owned);
            let chosen = choose_path(&edges, &rule);
            prop_assert!(
                chosen.path().is_none(),
                "choose_path banned cluster yields no path"
            );
        }
    );
}

#[tear_pbt::test]
fn choose_path_calling_twice_gives_same_answer() {
    let generated = gen::tuple((gen::vec(edge_gen(), 0..=8), rule_gen()));
    checked!(
        "choose_path_calling_twice_gives_same_answer",
        generated,
        |_cx, (edges, owned): (Vec<Edge>, RuleGen)| {
            let rule = rule_ref(&owned);
            let first: Chosen = choose_path(&edges, &rule);
            let second: Chosen = choose_path(&edges, &rule);
            prop_assert_eq!(first, second, "choose_path deterministic calling twice");
        }
    );
}

#[tear_pbt::test]
fn choose_path_hold_returns_held_edge_while_gone() {
    let generated = edge_path_gen();
    checked!(
        "choose_path_hold_returns_held_edge_while_gone",
        generated,
        |_cx, held: EdgePath| {
            let owned = RuleGen {
                hold: Some(held.clone()),
                ..RuleGen::default()
            };
            let rule = rule_ref(&owned);
            let chosen = choose_path(&[], &rule);
            prop_assert_eq!(
                chosen.path(),
                &Some(held),
                "choose_path hold keeps dialling held edge while gone"
            );
        }
    );
}

#[tear_pbt::test]
fn candidates_dedups_by_registrar_url_in_order_seen() {
    checked!(
        "candidates_dedups_by_registrar_url_in_order_seen",
        gen::vec(advert_gen(), 0..=8),
        |_cx, adverts: Vec<Advert>| {
            let out = candidates(&adverts);
            let mut expected: Vec<String> = Vec::new();
            for a in &adverts {
                let url = a.registrar_url();
                if !expected.contains(&url) {
                    expected.push(url);
                }
            }
            let got: Vec<String> = out.iter().map(|e| e.url().clone()).collect();
            prop_assert_eq!(
                got,
                expected,
                "candidates one per registrar url in order seen no silent loss or duplication"
            );
            let mut sorted = got.clone();
            sorted.sort();
            sorted.dedup();
            prop_assert_eq!(sorted.len(), got.len(), "candidates no duplicate urls");
        }
    );
}

#[tear_pbt::test]
fn assemble_with_includes_every_answered_lan_advert_after_candidates_dedup() {
    checked!(
        "assemble_with_includes_every_answered_lan_advert_after_candidates_dedup",
        gen::vec(advert_gen(), 0..=8),
        |_cx, adverts: Vec<Advert>| {
            let expected = candidates(&adverts);
            let expected_urls: Vec<String> = expected.iter().map(|e| e.url().clone()).collect();
            let status = assemble_with(Some(&adverts), None, None, |_| true, |_| None, |_| None, 0);
            let got: Vec<String> = status.edges().iter().map(|e| e.url().clone()).collect();
            prop_assert_eq!(
                got,
                expected_urls,
                "assemble_with includes every answered lan advert after candidates dedup"
            );
            prop_assert!(
                got.iter().collect::<std::collections::BTreeSet<_>>().len() == got.len(),
                "assemble_with no duplicate urls"
            );
            prop_assert_eq!(
                status.reachable(),
                !status.edges().is_empty(),
                "assemble_with reachable derived from edges"
            );
        }
    );
}

#[tear_pbt::test]
fn assemble_with_configured_url_added_once_when_answered_and_not_duplicate() {
    let generated = gen::tuple((
        gen::vec(advert_gen(), 0..=6),
        pool(&[
            "http://a",
            "http://a/",
            "http://a///",
            "http://b",
            "http://c",
            "http://b/",
            "https://d",
        ]),
        gen::option(pool(&["a:1", "a:2333", "[fe80::1]:2333", "a:0", "a:x"])),
    ));
    checked!(
        "assemble_with_configured_url_added_once_when_answered_and_not_duplicate",
        generated,
        |_cx, (adverts, configured, tunnel): (Vec<Advert>, String, Option<String>)| {
            let lan = candidates(&adverts);
            let mut expected_urls: Vec<String> = lan.iter().map(|e| e.url().clone()).collect();
            let mut trimmed_configured = configured.trim().to_string();
            while trimmed_configured.ends_with('/') {
                trimmed_configured.pop();
            }
            let already = expected_urls.iter().any(|u| u == &trimmed_configured);
            let should_add = plain_http_url(&trimmed_configured) && !already;
            if should_add {
                expected_urls.push(trimmed_configured.clone());
            }
            let status = assemble_with(
                Some(&adverts),
                Some(&configured),
                tunnel.as_deref(),
                |_| true,
                |_| None,
                |_| None,
                0,
            );
            let got: Vec<String> = status.edges().iter().map(|e| e.url().clone()).collect();
            prop_assert_eq!(
                got,
                expected_urls,
                "assemble_with configured url added once when answered and not duplicate"
            );
            prop_assert!(
                got.iter().collect::<std::collections::BTreeSet<_>>().len() == got.len(),
                "assemble_with configured no duplicate urls"
            );
        }
    );
}

#[tear_pbt::test]
fn assemble_with_listed_officials_are_added_without_duplicates_and_capped() {
    let peers: Vec<OfficialPeer> = (0..(MAX_OFFICIALS + 5))
        .map(|i| {
            OfficialPeer::build()
                .cluster("c0".to_string())
                .url(format!("http://p{i}"))
                .tunnel(format!("p{i}:1"))
                .done()
        })
        .chain(std::iter::once(
            OfficialPeer::build()
                .cluster("c0".to_string())
                .url("http://a".to_string())
                .tunnel("a:1".to_string())
                .done(),
        ))
        .collect();
    let status = assemble_with(
        None,
        Some("http://a"),
        None,
        |_| true,
        |url| {
            if url == "http://a" {
                Some(DescribedPeers::into_described(peers.clone()))
            } else {
                None
            }
        },
        |_| None,
        0,
    );
    let got: Vec<String> = status.edges().iter().map(|e| e.url().clone()).collect();
    prop_assert!(
        got.iter().collect::<std::collections::BTreeSet<_>>().len() == got.len(),
        "assemble_with listed officials no duplicate urls"
    );
    prop_assert!(
        got.len() <= 1 + MAX_OFFICIALS,
        "assemble_with listed officials capped at max officials"
    );
    prop_assert!(
        got.iter().any(|u| u == "http://a"),
        "assemble_with listed officials keeps original edge"
    );
}

struct DescribedPeers;

impl DescribedPeers {
    fn into_described(officials: Vec<OfficialPeer>) -> losos_edge_path::Described {
        losos_edge_path::Described::build()
            .gateway(false)
            .cluster(None)
            .member(None)
            .official_cluster(None)
            .officials(officials)
            .done()
    }
}

type EdgeStatusSequenceInput = (
    Vec<Edge>,
    bool,
    Option<String>,
    RuleGen,
    Vec<Net>,
    Vec<IpAddr>,
    Vec<bool>,
);

#[tear_pbt::test]
fn edge_status_found_then_route_and_mark_on_network_never_panic_for_arbitrary_sequences() {
    let generated = gen::tuple((
        gen::vec(arbitrary_edge_gen(), 0..=8),
        gen::bool(),
        gen::option(any_string()),
        rule_gen(),
        gen::vec(net_gen(), 0..=4),
        gen::vec(ip_gen(), 0..=4),
        gen::vec(gen::bool(), 0..=16),
    ));
    checked!(
        "edge_status_found_then_route_and_mark_on_network_never_panic_for_arbitrary_sequences",
        generated,
        |_cx,
         (edges, lan_searched, configured_url, owned, nets, resolved, ops): EdgeStatusSequenceInput| {
            let mut status = EdgeStatus::found(edges, lan_searched, configured_url);
            let rule = rule_ref(&owned);
            for op in ops {
                no_panic!(
                    "edge_status arbitrary sequence operation no panic",
                    if op {
                        status.route(&rule);
                    } else {
                        status.mark_on_network(&nets, |_| resolved.clone());
                    }
                );
            }
            no_panic!(
                "edge_status arbitrary sequence to_json no panic",
                status.to_json()
            );
        }
    );
}

#[tear_pbt::test]
fn edge_status_found_then_route_then_mark_on_network_never_panic() {
    checked!(
        "edge_status_found_then_route_then_mark_on_network_never_panic",
        gen::vec(arbitrary_edge_gen(), 0..=8),
        |_cx, edges: Vec<Edge>| {
            let mut status = EdgeStatus::found(edges, true, None);
            let owned = RuleGen::default();
            let rule = rule_ref(&owned);
            status.route(&rule);
            status.mark_on_network(&[], |_| Vec::new());
            prop_assert!(true, "edge_status found route mark_on_network no panic");
        }
    );
}

#[tear_pbt::test]
#[ignore = "known bug: plain_endpoint accepts an unbracketed host containing ':' (#1251)"]
fn plain_endpoint_rejects_unbracketed_hosts_containing_colon() {
    checked!(
        "plain_endpoint_rejects_unbracketed_hosts_containing_colon",
        gen::constant("a:1:2".to_string()),
        |_cx, endpoint: String| {
            prop_assert!(
                !plain_endpoint(&endpoint),
                "plain_endpoint rejects unbracketed hosts containing colon"
            );
        }
    );
}
