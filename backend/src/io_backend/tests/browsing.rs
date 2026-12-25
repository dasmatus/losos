use super::*;

/// A stand-in for systemd-resolved's Varlink socket at a path of its
/// own. `BrowseServices` is answered with `browse`, each message written
/// in two halves so the reader has to put it back together, and the
/// browse is then held open the way resolved holds it; `ResolveService`
/// gets `resolve(name)`.
fn fake_resolved(tag: &str, browse: Vec<&'static [u8]>, resolve: Answer) -> PathBuf {
    use std::io::{BufRead, Read};
    // A socket path must fit sockaddr_un's 108 bytes, and CI's TMPDIR
    // (/home/runner/work/_temp) plus tmpdir()'s name does not, so the
    // socket goes under /tmp when there is one.
    let base = Path::new("/tmp");
    let base = if base.is_dir() {
        base.to_path_buf()
    } else {
        std::env::temp_dir()
    };
    let dir = base.join(format!("losos-rv-{}-{tag}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("io.systemd.Resolve");
    std::fs::remove_file(&path).ok();
    let listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
    std::thread::spawn(move || {
        for conn in listener.incoming() {
            let Ok(mut conn) = conn else { return };
            let browse = browse.clone();
            std::thread::spawn(move || {
                let mut reader = std::io::BufReader::new(conn.try_clone().unwrap());
                let mut call = Vec::new();
                reader.read_until(0, &mut call).unwrap();
                call.pop();
                let call: serde_json::Value = serde_json::from_slice(&call).unwrap();
                let messages: Vec<&[u8]> = match call["method"].as_str().unwrap() {
                    "io.systemd.Resolve.BrowseServices" => {
                        assert_eq!(call["more"], true, "a browse needs more");
                        assert_eq!(call["parameters"]["type"], "_losos-edge._tcp");
                        browse
                    }
                    "io.systemd.Resolve.ResolveService" => {
                        resolve(call["parameters"]["name"].as_str().unwrap())
                            .into_iter()
                            .collect()
                    }
                    other => panic!("unexpected call {other}"),
                };
                for m in messages {
                    let (a, b) = m.split_at(m.len() / 2);
                    conn.write_all(a).unwrap();
                    std::thread::sleep(std::time::Duration::from_millis(20));
                    conn.write_all(b).unwrap();
                    conn.write_all(&[0]).unwrap();
                }
                // Hold the connection until lososd closes it.
                let _ = reader.read_to_end(&mut Vec::new());
            });
        }
    });
    path
}

fn edge_browse() -> &'static [u8] {
    br#"{"parameters":{"browserServiceData":[{"updateFlag":"added","family":10,"name":"edge demo","type":"_losos-edge._tcp","domain":"local","ifindex":2},{"updateFlag":"added","family":2,"name":"edge demo","type":"_losos-edge._tcp","domain":"local","ifindex":2},{"updateFlag":"added","family":2,"name":"gone","type":"_losos-edge._tcp","domain":"local","ifindex":2},{"updateFlag":"added","family":2,"name":"ghost","type":"_losos-edge._tcp","domain":"local","ifindex":2}]},"continues":true}"#
}

fn gone_browse() -> &'static [u8] {
    br#"{"parameters":{"browserServiceData":[{"updateFlag":"removed","family":2,"name":"gone","type":"_losos-edge._tcp","domain":"local","ifindex":2}]},"continues":true}"#
}

fn edge_resolved() -> &'static [u8] {
    br#"{"parameters":{"services":[{"priority":0,"weight":0,"port":8443,"hostname":"edge.local","addresses":[{"ifindex":2,"family":10,"address":[254,128,0,0,0,0,0,0,80,84,0,255,254,18,52,86]},{"ifindex":2,"family":2,"address":[192,168,100,1]}]}],"txt":["url=http://edge.local:8443","txtvers=1"],"canonical":{"name":"edge demo","type":"_losos-edge._tcp","domain":"local"},"flags":0}}"#
}

fn no_such_record() -> &'static [u8] {
    br#"{"error":"io.systemd.Resolve.NoSuchResourceRecord"}"#
}

fn settle() -> std::time::Duration {
    std::time::Duration::from_millis(400)
}

fn ceiling() -> std::time::Duration {
    std::time::Duration::from_secs(2)
}

#[test]
fn the_browse_finds_the_edges_still_there_and_resolves_each_once() {
    let socket = fake_resolved(
        "found",
        vec![edge_browse(), gone_browse()],
        |name| match name {
            // "gone" is answered like a live edge, so resolving it by
            // mistake would show as a second advert.
            "edge demo" | "gone" => Some(edge_resolved()),
            _ => Some(no_such_record()),
        },
    );
    let adverts = browse_lan_at(&socket, settle(), ceiling()).expect("the LAN was searched");
    assert_eq!(adverts.len(), 1, "{adverts:?}");
    assert_eq!(*adverts[0].name(), "edge demo");
    assert_eq!(*adverts[0].address(), "192.168.100.1");
    assert_eq!(adverts[0].registrar_url(), "http://edge.local:8443");
}

#[test]
fn a_quiet_lan_is_searched_and_empty() {
    // resolved sends nothing until it sees an instance.
    let socket = fake_resolved("quiet", vec![], |_| unreachable!());
    let started = std::time::Instant::now();
    assert_eq!(
        browse_lan_at(&socket, settle(), ceiling()),
        Some(Vec::new())
    );
    assert!(started.elapsed() >= settle());
    assert!(started.elapsed() < ceiling());
}

#[test]
fn no_resolved_or_a_refused_browse_is_a_lan_not_searched() {
    let missing = tmpdir().join("no-resolved-here");
    assert_eq!(browse_lan_at(&missing, settle(), ceiling()), None);
    let socket = fake_resolved(
        "refused",
        vec![br#"{"error":"org.varlink.service.MethodNotFound","parameters":{"method":"io.systemd.Resolve.BrowseServices"}}"#],
        |_| unreachable!(),
    );
    assert_eq!(browse_lan_at(&socket, settle(), ceiling()), None);
    let socket = fake_resolved("garbage", vec![b"not varlink"], |_| unreachable!());
    assert_eq!(browse_lan_at(&socket, settle(), ceiling()), None);
}

#[test]
fn a_resolve_that_never_answers_costs_the_ceiling_and_no_more() {
    let socket = fake_resolved("stuck", vec![edge_browse()], |_| None);
    let started = std::time::Instant::now();
    assert_eq!(
        browse_lan_at(&socket, settle(), ceiling()),
        Some(Vec::new())
    );
    let took = started.elapsed();
    assert!(took >= ceiling(), "{took:?}");
    assert!(
        took < ceiling() + std::time::Duration::from_secs(1),
        "{took:?}"
    );
}
