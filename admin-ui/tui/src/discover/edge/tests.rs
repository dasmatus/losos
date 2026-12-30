use super::*;

/// A response with one PTR and one TXT record for `service`.
fn response(service: &str, text: &str) -> Vec<u8> {
    let name = |dotted: &str| {
        let mut out = Vec::new();
        for label in dotted.split('.') {
            out.push(u8::try_from(label.len()).unwrap_or(u8::MAX));
            out.extend_from_slice(label.as_bytes());
        }
        out.push(0);
        out
    };
    let mut strings = Vec::new();
    for string in text.split(' ') {
        strings.push(u8::try_from(string.len()).unwrap_or(u8::MAX));
        strings.extend_from_slice(string.as_bytes());
    }
    let instance = name(&format!("Losos-Edge.{service}"));
    let mut out = vec![0, 0, 0x84, 0, 0, 0, 0, 2, 0, 0, 0, 0];
    for (owner, kind, data) in [
        (name(service), 12, &instance),
        (instance.clone(), 16, &strings),
    ] {
        out.extend_from_slice(&owner);
        out.extend_from_slice(&[0, kind, 0, 1, 0, 0, 0, 120, 0]);
        out.push(u8::try_from(data.len()).unwrap_or(u8::MAX));
        out.extend_from_slice(data);
    }
    out
}

fn announced(url: &str) -> Vec<Edge> {
    Edge::parse(&response(
        "_losos-edge._tcp.local",
        &format!("url={url} tunnel=losos-edge.local:2333"),
    ))
}

#[test]
fn an_edge_is_read_with_its_address() {
    let edge = Edge {
        name: "losos-edge".into(),
        url: "http://losos-edge.local:8443".into(),
    };
    assert_eq!(announced("http://losos-edge.local:8443/"), [edge]);
    assert_eq!(announced("http://192.168.1.4:8443").len(), 1);
}

#[test]
fn an_address_away_from_this_network_is_left_out() {
    for url in [
        "https://edge.example.org",
        "http://127.0.0.1:8082",
        "http://93.184.216.34",
        "http://losos-edge.local/somewhere",
        "file:///etc/passwd",
    ] {
        assert_eq!(announced(url), [], "{url}");
    }
}

#[test]
fn a_box_is_not_an_edge() {
    let packet = response("_losos._tcp.local", "url=http://mattbox.local");
    assert_eq!(Edge::parse(&packet), []);
}
