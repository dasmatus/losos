use sha2::{Digest, Sha256};

use super::common::io;
use crate::self_update::{Options, SelfUpdate};

struct Serving {
    base: String,
    thread: std::thread::JoinHandle<()>,
}

fn serving(requests: usize, tag: &str, binary: &[u8]) -> Serving {
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let port = server.server_addr().to_ip().unwrap().port();
    let base = format!("http://127.0.0.1:{port}");
    let name = format!("losos-linux-x86_64-{tag}");
    let checksum = format!("{}  {name}\n", hex::encode(Sha256::digest(binary)));
    let json = serde_json::json!({
        "tag_name": tag,
        "assets": [
            {"name": name.clone(), "browser_download_url": format!("{base}/download/{name}")},
            {"name": format!("{name}.sha256"), "browser_download_url": format!("{base}/download/{name}.sha256")},
        ],
    })
    .to_string();
    let binary = binary.to_vec();
    let thread = std::thread::spawn(move || {
        for _ in 0..requests {
            let request = server.recv().unwrap();
            let url = request.url().to_string();
            let response = if url.contains("/releases/") {
                tiny_http::Response::from_string(json.clone())
            } else if url.ends_with(".sha256") {
                tiny_http::Response::from_string(checksum.clone())
            } else {
                tiny_http::Response::from_data(binary.clone())
            };
            let _ = request.respond(response);
        }
    });
    Serving { base, thread }
}

impl Serving {
    fn join(self) {
        self.thread.join().unwrap();
    }
}

fn case(
    requests: usize,
    tag: &str,
    current: &str,
    check: bool,
    force: bool,
    expected: &[u8],
    said: &str,
) {
    let server = serving(requests, tag, b"new binary");
    let (mut io, out) = io();
    let dir = tempfile::tempdir().unwrap();
    let exe = dir.path().join("losos");
    std::fs::write(&exe, b"old").unwrap();
    let opts = Options {
        check,
        tag: None,
        force,
    };
    assert_eq!(
        SelfUpdate::run_with_paths(
            &mut io,
            &opts,
            &server.base,
            current,
            &exe,
            "linux",
            "x86_64"
        )
        .unwrap(),
        0
    );
    assert_eq!(std::fs::read(&exe).unwrap(), expected);
    let text = out.text();
    assert!(text.contains(said), "{text}");
    server.join();
}

#[test]
fn end_to_end_check_skip_force_and_install() {
    case(1, "v9.9.9", "0.1.0", true, false, b"old", "9.9.9");
    case(1, "v0.1.0", "0.1.0", false, false, b"old", "up to date");
    case(3, "v0.1.0", "0.1.0", false, true, b"new binary", "updated");
    case(3, "v9.9.9", "0.1.0", false, false, b"new binary", "updated");
}
