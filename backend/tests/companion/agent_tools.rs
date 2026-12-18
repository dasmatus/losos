//! `GET /api/agents/tools`: the box's API as MCP tools, only those the
//! caller reaches.

use super::*;

/// The names of the tools a listing holds.
fn names(listing: &Value) -> Vec<String> {
    listing["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn the_spare_key_lists_every_tool_and_the_companion_its_own() {
    let (addr, _) = login();
    let d = Daemon::start(&addr, true);
    let spare = std::fs::read_to_string(d.dir.path().join("token")).unwrap();

    let (status, all) = d.call("GET", "/api/agents/tools", Some(spare.trim()));
    assert_eq!(status, 200, "{all}");
    let every = names(&all);
    assert!(every.len() > 150, "{} tools", every.len());
    for name in ["whoami", "mail_send", "factory_reset", "sdsmm_send"] {
        assert!(every.iter().any(|n| n == name), "{name} is missing");
    }
    assert!(!every.iter().any(|n| n.contains("recovery")));
    let send = all["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["name"] == "mail_send")
        .unwrap();
    assert_eq!(send["annotations"]["destructiveHint"], true);
    assert_eq!(send["_meta"]["losos/method"], "POST");
    assert_eq!(send["_meta"]["losos/path"], "/api/mail/send");
    assert_eq!(
        send["inputSchema"]["properties"]["confirm"]["const"],
        "mail_send"
    );

    // With nothing granted the companion reads, and is offered only reads.
    let (status, listing) = d.call("GET", "/api/agents/tools", Some(ADA));
    assert_eq!(status, 200, "{listing}");
    for tool in listing["tools"].as_array().unwrap() {
        assert_eq!(
            tool["annotations"]["readOnlyHint"], true,
            "{}",
            tool["name"]
        );
    }
    let own = names(&listing);
    assert!(own.iter().any(|n| n == "mail_read"), "{own:?}");
    assert!(own.iter().any(|n| n == "settings"), "{own:?}");
    assert!(
        !own.iter().any(|n| n == "mail_send" || n == "sdsmm_chats"),
        "{own:?}"
    );

    assert_eq!(d.call("GET", "/api/agents/tools", None).0, 401);
}
