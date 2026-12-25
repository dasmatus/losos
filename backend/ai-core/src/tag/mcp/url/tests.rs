use super::*;
use alloc::vec;

fn pin(url: &str, found: &Result<Vec<IpAddr>, String>) -> Result<String, String> {
    McpUrl::parse(url)?.pin(&|_, _| found.clone())
}

#[test]
fn a_local_endpoint_is_pinned_to_the_address_it_resolved_to() {
    let here = Ok(vec!["127.0.0.1".parse().unwrap()]);
    assert_eq!(
        pin("http://127.0.0.1:9999/mcp", &here).unwrap(),
        "127.0.0.1:9999:127.0.0.1"
    );
    let here = Ok(vec!["::1".parse().unwrap()]);
    assert_eq!(pin("http://[::1]/mcp", &here).unwrap(), "[::1]:80:::1");
    let away = Err("no such name".to_string());
    assert_eq!(
        pin("https://app.localhost/mcp", &away).unwrap(),
        "app.localhost:443:127.0.0.1"
    );
    assert_eq!(
        pin("http://notes.lan/mcp", &away),
        Err("the MCP host did not resolve: no such name".into())
    );
}

#[test]
fn a_name_that_leads_off_the_network_is_refused() {
    let public = Ok(vec!["93.184.216.34".parse().unwrap()]);
    let refused = pin("http://example.org/mcp", &public).unwrap_err();
    assert!(refused.contains("non-local address"), "{refused}");
}

#[test]
fn unsafe_shapes_are_refused_without_a_lookup() {
    for bad in [
        "http://user:pass@127.0.0.1/mcp",
        "http://user@127.0.0.1/mcp",
        "file:///etc/passwd",
        "ftp://127.0.0.1/mcp",
        "javascript:alert(1)",
        "http://127.0.0.1/mcp\nX",
        "http://127.0.0.1/mcp#x",
        "http://0.0.0.0/mcp",
        "http://8.8.8.8/mcp",
        "http://[2001:4860:4860::8888]/mcp",
        "http://a_b.lan/mcp",
    ] {
        assert!(McpUrl::parse(bad).is_err(), "{bad}");
    }
    assert!(McpUrl::parse("http://notes.lan:9000/mcp").is_ok());
}
