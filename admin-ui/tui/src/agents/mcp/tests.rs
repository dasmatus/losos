use super::*;

#[test]
fn every_tool_reads_a_route_the_companion_reaches() {
    for t in MCP_TOOLS {
        assert!(
            losos_access::COMPANION_ROUTES.contains(&t.route),
            "{} reads {}, which the box keeps from the companion",
            t.name,
            t.route
        );
        let given: Map<String, Value> = t
            .params
            .iter()
            .map(|p| (p.name.into(), json!("x1")))
            .collect();
        let path = t.path(&Value::Object(given)).unwrap();
        assert!(losos_access::companion_route("GET", &path), "{path}");
    }
    // The list of the box's tools is read by the client, not a tool.
    for route in losos_access::COMPANION_ROUTES
        .iter()
        .filter(|r| **r != "/api/agents/tools")
    {
        assert!(
            MCP_TOOLS.iter().any(|t| t.route == *route),
            "{route} is open to the companion but no tool reads it"
        );
    }
}

#[test]
fn a_message_id_fills_its_segment_and_nothing_more() {
    let read = tool("mail_read").unwrap();
    assert_eq!(
        read.path(&json!({ "id": "Ma1b-2_c" })).unwrap(),
        "/api/mail/messages/Ma1b-2_c"
    );
    for bad in ["../settings", "m1/html", "m1?x=1", "m 1", ""] {
        assert!(read.path(&json!({ "id": bad })).is_err(), "{bad}");
    }
    let search = tool("mail_search").unwrap();
    assert_eq!(
        search
            .path(&json!({ "folder": "inbox1", "query": "invoice" }))
            .unwrap(),
        "/api/mail/messages?mailbox=inbox1&q=invoice"
    );
    assert!(search.path(&json!({ "query": "invoice" })).is_err());
}

#[test]
fn arguments_become_a_query_and_nothing_else() {
    let find = tool("cloud_find_files").unwrap();
    assert_eq!(
        find.path(&json!({ "query": "tax 2025 & more" })).unwrap(),
        "/api/cloud/files?q=tax+2025+%26+more"
    );
    assert!(find.path(&json!({})).is_err());
    assert!(find.path(&json!({ "query": "  " })).is_err());
    assert!(find.path(&json!({ "query": 3 })).is_err());
    assert!(find.path(&json!({ "query": "a", "path": "/" })).is_err());
    assert!(find.path(&json!({ "query": "x".repeat(501) })).is_err());
    let list = tool("cloud_list_folder").unwrap();
    assert_eq!(list.path(&Value::Null).unwrap(), "/api/cloud/files");
    assert_eq!(
        list.path(&json!({ "path": "/Documents/Á b" })).unwrap(),
        "/api/cloud/files?path=%2FDocuments%2F%C3%81+b"
    );
    let repos = tool("git_list_repositories").unwrap();
    assert_eq!(repos.path(&json!({})).unwrap(), "/api/repos/repos");
}
