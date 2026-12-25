//! What the MCP registry takes in, and whose its entries stay.

use losos_ctl::tag::mcps::HostName;

use super::*;

#[test]
fn registry_validation_refuses_unsafe_entries() {
    // An HTTP MCP must be local/self-hosted only. A public hosted
    // endpoint is refused: public hosted https, a public IP literal,
    // and a hostname that resolves to a public address alike.
    for public in [
        "https://mcp.example.org/mcp",
        "https://example.org/mcp",
        "https://example.com/",
        "https://8.8.8.8/mcp",
        "https://1.1.1.1/",
        "https://[2606:4700:4700::1111]/mcp",
        "http://93.184.216.34/mcp",
        "http://[2001:4860:4860::8888]/mcp",
    ] {
        assert!(
            http_entry("remote", public).checked(&Dns::lookup).is_err(),
            "{public}"
        );
    }
    // The store's quadlets publish their MCPs on loopback: loopback
    // literals (`127.0.0.1`, `::1`, `localhost`, `*.localhost`) are
    // local endpoints and are accepted.
    for local in [
        "http://127.0.0.1:9999/mcp",
        "http://127.42.1.7/mcp",
        "http://[::1]:9999/mcp",
        "http://localhost/mcp",
        "http://localhost:1234/mcp",
        "http://app.localhost/mcp",
        "https://mcp.localhost:8443/mcp",
    ] {
        assert!(
            http_entry("remote", local).checked(&Dns::lookup).is_ok(),
            "{local}"
        );
    }
    // Private / link-local / unique-local IP literals are local too.
    for local in [
        "http://10.0.0.5/mcp",
        "http://172.16.0.9/mcp",
        "http://172.31.255.1/mcp",
        "http://192.168.1.4/mcp",
        "http://169.254.10.20/mcp",
        "http://[fc00::1]/mcp",
        "http://[fd12:3456:789a::1]/mcp",
        "http://[fe80::1]/mcp",
    ] {
        assert!(
            http_entry("remote", local).checked(&Dns::lookup).is_ok(),
            "{local}"
        );
    }
    // Other unsafe shapes stay refused: userinfo, non-http(s), and
    // addresses that are not local/self-hosted at all.
    for bad in [
        "http://user:pass@mcp.example.org/mcp",
        "http://user:pass@127.0.0.1/mcp",
        "file:///etc/passwd",
        "ftp://127.0.0.1/mcp",
        "javascript:alert(1)",
        "http://0.0.0.0/mcp",
        "http://[::]/mcp",
        "http://255.255.255.255/mcp",
        "http://224.0.0.1/mcp",
        "http://100.64.0.1/mcp",
        "http://192.0.2.1/mcp",
    ] {
        assert!(
            http_entry("remote", bad).checked(&Dns::lookup).is_err(),
            "{bad}"
        );
    }
    assert!(HostName("127.0.0.1").is_loopback());
    assert!(HostName("[::1]").is_loopback());
    assert!(HostName("::1").is_loopback());
    assert!(HostName("localhost").is_loopback());
    assert!(HostName("foo.localhost").is_loopback());
    assert!(!HostName("mcp.example.org").is_loopback());
    assert!(!HostName("192.168.1.4").is_loopback());
    let mut bad = http_entry("Remote!", "http://127.0.0.1/mcp");
    assert!(bad.checked(&Dns::lookup).is_err());
    bad.slug = "remote".into();
    bad.display = String::new();
    assert!(bad.checked(&Dns::lookup).is_err());
}

#[test]
fn a_local_command_is_absolute_or_known_and_holds_no_secret() {
    let local = McpEntry {
        slug: "local".into(),
        display: "Local".into(),
        transport: Transport::Stdio {
            command: "bin/fake".into(),
            args: vec![],
        },
        enabled: true,
        owner: "eva".into(),
        granted: Vec::new(),
    };
    assert!(
        local.checked(&Dns::lookup).is_err(),
        "a command is an absolute path"
    );
    let mut secret = local;
    secret.transport = Transport::Stdio {
        command: "/usr/bin/fake".into(),
        args: vec!["--token=abcd".into()],
    };
    assert!(
        secret.checked(&Dns::lookup).is_err(),
        "no secret in the registry"
    );

    // The store's quadlets use a socat bridge to a local socket. A
    // bare, allowlisted command with literal args is a valid entry.
    let socat = McpEntry {
        slug: "quadlet".into(),
        display: "Quadlet".into(),
        transport: Transport::Stdio {
            command: "socat".into(),
            args: vec!["-".into(), "UNIX-CONNECT:/run/losos/mcp/x.sock".into()],
        },
        enabled: true,
        owner: "everyone".into(),
        granted: Vec::new(),
    };
    socat.checked(&Dns::lookup).unwrap();
    let shell = McpEntry {
        transport: Transport::Stdio {
            command: "sh".into(),
            args: vec![],
        },
        ..socat
    };
    assert!(
        shell.checked(&Dns::lookup).is_err(),
        "no unlisted bare command"
    );
}

#[test]
fn install_list_remove_and_reload_keep_ownership_and_limits() {
    let dir = temp_dir("registry");
    let path = dir.join("mcps.json");
    let mut registry = Registry::default();
    let entry = http_entry("remote", "http://127.0.0.1:9000/mcp");
    registry
        .install("eva", false, entry.clone(), &Dns::lookup)
        .unwrap();
    // A person cannot take someone else's entry; an admin can.
    assert!(registry
        .install(
            "bob",
            false,
            McpEntry {
                owner: "bob".into(),
                ..entry.clone()
            },
            &Dns::lookup
        )
        .is_err());
    assert!(registry.find("remote").is_some());
    assert_eq!(registry.list("eva", false).len(), 1);
    assert_eq!(registry.list("bob", false).len(), 0);
    assert_eq!(registry.list("bob", true).len(), 1);

    mcps::save_to(&registry, &path).unwrap();
    let raw = std::fs::read_to_string(&path).unwrap();
    assert!(!raw.to_ascii_lowercase().contains("token="));
    let loaded = mcps::load_from(&path);
    assert_eq!(loaded.entries, registry.entries);

    let mut loaded = loaded;
    assert!(loaded.remove("bob", false, "remote").is_err());
    loaded.remove("eva", false, "remote").unwrap();
    assert!(loaded.find("remote").is_none());
    // A malformed or absent state file is an empty registry, not a failed turn.
    std::fs::write(&path, "{not json").unwrap();
    assert_eq!(mcps::load_from(&path).entries.len(), 0);
    assert_eq!(mcps::load_from(&dir.join("absent.json")).entries.len(), 0);
}
