use super::resolver::LocalResolver;
use super::*;

fn name(out: &mut Vec<u8>, dotted: &str) {
    for label in dotted.split('.') {
        out.push(u8::try_from(label.len()).unwrap_or(u8::MAX));
        out.extend_from_slice(label.as_bytes());
    }
    out.push(0);
}

fn record(out: &mut Vec<u8>, owner: &str, kind: u16, data: &[u8]) {
    name(out, owner);
    out.extend_from_slice(&kind.to_be_bytes());
    out.extend_from_slice(&[0x80, 1, 0, 0, 0, 10]);
    out.extend_from_slice(&u16::try_from(data.len()).unwrap_or(u16::MAX).to_be_bytes());
    out.extend_from_slice(data);
}

/// What systemd-resolved sends back to a one-shot query: the questions
/// echoed, then the answers, here with one for another host too.
fn answer(question: &[u8], host: &str, v4: [u8; 4]) -> Vec<u8> {
    let mut out = vec![0, 0, 0x84, 0, 0, 2, 0, 3, 0, 0, 0, 0];
    out.extend_from_slice(&question[12..]);
    record(&mut out, host, 1, &v4);
    let mut v6 = [0u8; 16];
    v6[0] = 0xfe;
    v6[1] = 0x80;
    v6[15] = 7;
    record(&mut out, host, 28, &v6);
    record(&mut out, "laptop.local", 1, &[192, 168, 1, 9]);
    out
}

/// A responder on loopback that answers every query for `host` once.
fn responder(host: &'static str, v4: [u8; 4]) -> SocketAddr {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let at = socket.local_addr().unwrap();
    std::thread::spawn(move || {
        let mut buf = [0u8; 1500];
        while let Ok((len, from)) = socket.recv_from(&mut buf) {
            let question = buf[..len].to_vec();
            if question == LocalName::of(host).unwrap().query() {
                let _ = socket.send_to(&answer(&question, host, v4), from);
            }
        }
    });
    at
}

#[test]
fn only_names_under_local_are_asked_on_the_lan() {
    assert_eq!(
        LocalName::of("Chill-Losos.local."),
        Some(LocalName("chill-losos.local".into()))
    );
    assert!(LocalName::of("box.home.local").is_some());
    for other in [
        "local",
        ".local",
        "box..local",
        "losos.dasmat.us",
        "192.168.1.2",
        "localhost",
    ] {
        assert_eq!(LocalName::of(other), None, "{other}");
    }
}

#[test]
fn the_query_asks_for_both_families_by_unicast() {
    let query = LocalName::of("chill-losos.local").unwrap().query();
    assert_eq!(&query[4..6], &[0, 2]);
    assert!(query.windows(12).any(|window| window == b"\x0bchill-losos"));
    assert_eq!(&query[query.len() - 4..], &[0, 28, 0x80, 0x01]);
    assert_eq!(
        LocalName::of("chill-losos.local").unwrap().answers(&query),
        [] as [std::net::IpAddr; 0]
    );
}

#[test]
fn an_answer_gives_the_names_own_addresses() {
    let host = LocalName::of("chill-losos.local").unwrap();
    let found = host.answers(&answer(
        &host.query(),
        "chill-losos.local",
        [192, 168, 1, 20],
    ));
    assert_eq!(found.len(), 2);
    assert_eq!(found[0], IpAddr::V4(Ipv4Addr::new(192, 168, 1, 20)));
    assert!(found[1].is_ipv6());
    let whole = answer(&host.query(), "chill-losos.local", [10, 0, 0, 1]);
    for cut in 0..whole.len() {
        let _ = host.answers(&whole[..cut]);
    }
}

#[test]
fn link_local_answers_keep_the_interface_and_ipv4_comes_first() {
    let from: SocketAddr = "[fe80::1%3]:5353".parse().unwrap();
    let found = Scoped::new(from).apply(&[
        IpAddr::V6("fe80::7".parse().unwrap()),
        IpAddr::V4(Ipv4Addr::new(192, 168, 1, 20)),
    ]);
    assert!(found[0].is_ipv4());
    let SocketAddr::V6(v6) = found[1] else {
        panic!("{found:?}")
    };
    assert_eq!(v6.scope_id(), 3);
}

#[test]
fn a_box_that_answers_is_reached_on_its_port() {
    let group = responder("chill-losos.local", [127, 0, 0, 1]);
    let resolver = LocalResolver::at(vec![group], Duration::from_secs(2));
    let found = resolver.lookup("chill-losos.local:443").unwrap();
    assert_eq!(found[0], "127.0.0.1:443".parse().unwrap());
}

#[test]
fn other_names_go_to_the_system_resolver() {
    let resolver = LocalResolver::at(Vec::new(), Duration::from_millis(50));
    let found = resolver.lookup("127.0.0.1:8080").unwrap();
    assert_eq!(found, ["127.0.0.1:8080".parse::<SocketAddr>().unwrap()]);
    assert!(resolver.lookup("no-port").is_err());
}

#[test]
fn a_name_nobody_answers_is_asked_once() {
    let silent = UdpSocket::bind("127.0.0.1:0").unwrap();
    let resolver = LocalResolver::at(
        vec![silent.local_addr().unwrap()],
        Duration::from_millis(300),
    );
    let start = Instant::now();
    let first = resolver.lookup("nobody-here.local:443");
    assert!(start.elapsed() >= Duration::from_millis(300));
    if let Err(error) = first {
        assert!(error.to_string().contains("over mDNS"), "{error}");
    }
    let again = Instant::now();
    let _ = resolver.lookup("nobody-here.local:443");
    assert!(
        again.elapsed() < Duration::from_millis(300),
        "asked on the LAN again"
    );
}

#[test]
fn requests_reach_a_box_by_its_local_name() {
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let port = server.server_addr().to_ip().unwrap().port();
    std::thread::spawn(move || {
        if let Ok(request) = server.recv() {
            let _ = request.respond(tiny_http::Response::from_string("hello"));
        }
    });
    let group = responder("quiet-losos.local", [127, 0, 0, 1]);
    let agent = ureq::AgentBuilder::new()
        .resolver(LocalResolver::at(vec![group], Duration::from_secs(2)))
        .build();
    let body = agent
        .get(&format!("http://quiet-losos.local:{port}/"))
        .call()
        .unwrap()
        .into_string()
        .unwrap();
    assert_eq!(body, "hello");
}
