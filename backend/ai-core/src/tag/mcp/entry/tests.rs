//! What may be registered as an MCP server.

use super::*;
use alloc::vec;

fn entry(transport: Transport) -> McpEntry {
    McpEntry {
        slug: "local".into(),
        display: "Local".into(),
        transport,
        enabled: true,
        owner: "eva".into(),
        granted: Vec::new(),
    }
}

fn command(command: &str, args: &[&str]) -> McpEntry {
    entry(Transport::Stdio {
        command: command.into(),
        args: args.iter().map(|arg| String::from(*arg)).collect(),
    })
}

#[test]
fn a_command_is_an_absolute_path_or_the_stores_bridge() {
    let bridge = ["-", "UNIX-CONNECT:/run/losos/mcp/x.sock"];
    assert!(command("socat", &bridge).well_formed().is_ok());
    assert!(command("/usr/bin/fake", &[]).well_formed().is_ok());
    for refused in ["", "sh", "bin/fake", "/usr/bin/fake\n"] {
        assert!(command(refused, &[]).well_formed().is_err(), "{refused}");
    }
}

#[test]
fn an_entry_holds_no_credential() {
    for secret in ["--token=abcd", "API_KEY=x", "http://eva@host/"] {
        let refused = command("/usr/bin/fake", &[secret]).well_formed();
        assert!(refused.unwrap_err().contains("no tokens"), "{secret}");
    }
}

#[test]
fn a_name_a_maker_and_few_grants() {
    let good = command("/usr/bin/fake", &[]);
    let bad = [
        McpEntry {
            slug: "Remote!".into(),
            ..good.clone()
        },
        McpEntry {
            display: String::new(),
            ..good.clone()
        },
        McpEntry {
            owner: String::new(),
            ..good.clone()
        },
        McpEntry {
            granted: vec!["a".into(); 17],
            ..good.clone()
        },
        McpEntry {
            granted: vec!["Not A Slug".into()],
            ..good.clone()
        },
    ];
    for one in bad {
        assert!(one.well_formed().is_err(), "{one:?}");
    }
    let granted = McpEntry {
        granted: vec!["*".into(), "gardener".into()],
        ..good
    };
    assert!(granted.well_formed().is_ok());
    assert!(granted.grants("anyone"));
}

#[test]
fn an_endpoint_is_resolved_only_by_the_full_check() {
    let offline = entry(Transport::Http {
        url: "http://notes.lan/mcp".into(),
    });
    assert!(offline.well_formed().is_ok());
    assert!(offline.checked(&|_, _| Err("away".into())).is_err());
    let here = |_: &str, _: u16| Ok(vec!["10.0.0.5".parse().unwrap()]);
    assert!(offline.checked(&here).is_ok());
}
