use losos_edge_path::plain_endpoint;

#[test]
fn accepts_well_formed_endpoints() {
    let accepts = [
        "gw.local:2333",
        "192.168.1.2:2333",
        "edge.example:1",
        "[fe80::1]:2333",
        "[::1]:65535",
        "a_b-c.d:80",
    ];
    for endpoint in accepts {
        assert!(plain_endpoint(endpoint), "{endpoint}");
    }
}

#[test]
fn rejects_malformed_endpoints() {
    let rejects = [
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
    ];
    for endpoint in rejects {
        assert!(!plain_endpoint(endpoint), "{endpoint}");
    }

    let long_host = format!("{}:2333", "a".repeat(254));
    assert!(!plain_endpoint(&long_host));
}
