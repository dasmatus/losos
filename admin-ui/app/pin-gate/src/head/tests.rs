use super::*;

fn lines(text: &str) -> Vec<String> {
    text.split("\r\n").map(str::to_string).collect()
}

#[test]
fn a_tunnel_names_its_host_and_port() {
    let target = Head::target(&lines(
        "CONNECT box.local:443 HTTP/1.1\r\nHost: box.local:443",
    ))
    .unwrap();
    assert_eq!(
        target,
        Target::Connect {
            host: "box.local".into(),
            port: 443
        }
    );
    let target = Head::target(&lines("CONNECT [fd00::1]:8443 HTTP/1.1")).unwrap();
    assert_eq!(
        target,
        Target::Connect {
            host: "fd00::1".into(),
            port: 8443
        }
    );
}

#[test]
fn a_plain_request_loses_the_address_and_the_proxy_header() {
    let target = Head::target(&lines(
        "GET http://box.local/api/health HTTP/1.1\r\nHost: box.local\r\nProxy-Connection: keep-alive",
    ))
    .unwrap();
    let Target::Plain { host, port, head } = target else {
        panic!("not plain")
    };
    assert_eq!((host.as_str(), port), ("box.local", 80));
    assert_eq!(
        head,
        b"GET /api/health HTTP/1.1\r\nHost: box.local\r\n\r\n".to_vec()
    );
}

#[test]
fn anything_else_is_refused() {
    assert!(Head::target(&lines("GET /relative HTTP/1.1")).is_err());
    assert!(Head::target(&lines("GET ftp://box/ HTTP/1.1")).is_err());
    assert!(Head::target(&lines("CONNECT :443 HTTP/1.1")).is_err());
}
