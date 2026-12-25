//! The options of the tunnel's two halves.

use super::mode_name;
use losos_registrar::opts::{parse, Mode};

#[test]
fn the_tunnel_halves_parse() {
    let args = |a: &[&str]| {
        a.iter()
            .map(std::string::ToString::to_string)
            .collect::<Vec<_>>()
    };
    match parse(args(&[
        "tunnel-server",
        "--identity-dir",
        "/var/lib/losos-tunnel",
        "--config",
        "/etc/losos-tunnel/server.json",
    ])) {
        Ok(Mode::TunnelServer(o)) => {
            assert_eq!(o.listen().to_string(), "[::]:2333");
            assert_eq!(o.identity_dir().to_str(), Some("/var/lib/losos-tunnel"));
            assert_eq!(o.config().to_str(), Some("/etc/losos-tunnel/server.json"));
        }
        other => panic!("expected tunnel-server, got {}", mode_name(&other)),
    }
    match parse(args(&[
        "tunnel-server",
        "--listen",
        "0.0.0.0:7000",
        "--identity-dir",
        "d",
        "--config",
        "c",
    ])) {
        Ok(Mode::TunnelServer(o)) => assert_eq!(o.listen().to_string(), "0.0.0.0:7000"),
        other => panic!("expected tunnel-server, got {}", mode_name(&other)),
    }
    assert!(parse(args(&[
        "tunnel-server",
        "--listen",
        "nowhere",
        "--identity-dir",
        "d",
        "--config",
        "c"
    ]))
    .is_err());
    assert!(parse(args(&["tunnel-server", "--config", "c"])).is_err());
    match parse(args(&[
        "tunnel-client",
        "--config",
        "/run/losos-tunnel/client.json",
    ])) {
        Ok(Mode::TunnelClient { config }) => assert_eq!(config, "/run/losos-tunnel/client.json"),
        other => panic!("expected tunnel-client, got {}", mode_name(&other)),
    }
}
