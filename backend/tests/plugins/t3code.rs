//! The T3 Code runner's page, through the real daemon and a Docker that is
//! a Unix socket with canned answers.

use super::*;
use std::os::unix::net::UnixListener;
use std::sync::{Arc, Mutex};

/// The mesh's Docker with copy 1 waiting, copy 2 ended and a disk of copy 3.
struct Docker {
    dir: TempDir,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Docker {
    fn start() -> Docker {
        let dir = TempDir::new().unwrap();
        std::fs::create_dir(dir.path().join("mesh")).unwrap();
        let socket = UnixListener::bind(dir.path().join("mesh/docker.sock")).unwrap();
        let asked = Arc::new(Mutex::new(Vec::new()));
        let log = asked.clone();
        std::thread::spawn(move || {
            for stream in socket.incoming() {
                let mut stream = stream.unwrap();
                let mut head = [0u8; 4096];
                let read = stream.read(&mut head).unwrap();
                let head = String::from_utf8_lossy(&head[..read]).into_owned();
                let line = head.split(" HTTP/").next().unwrap().to_string();
                let (status, body) = Docker::answer(&line);
                log.lock().unwrap().push(line);
                let length = match status {
                    204 => String::new(),
                    _ => format!("Content-Length: {}\r\n", body.len()),
                };
                let head = format!("HTTP/1.1 {status} X\r\n{length}Connection: close\r\n\r\n");
                let _ = stream.write_all(&[head.as_bytes(), &body].concat());
            }
        });
        Docker { dir, asked }
    }

    fn answer(line: &str) -> (u16, Vec<u8>) {
        let copy = |n: &str, state: &str| json!({"Names": [format!("/t3code-{n}")], "Labels": {"losos.t3code": n}, "State": state});
        let disk = |n: &str| json!({"Name": format!("t3code-{n}"), "Labels": {"losos.t3code": n}});
        let (path, query) = line.split_once('?').unwrap_or((line, ""));
        let body = match path {
            "GET /containers/json" => json!([copy("1", "running"), copy("2", "exited")]),
            "GET /volumes" => json!({"Volumes": [disk("1"), disk("2"), disk("3")]}),
            "GET /containers/t3code-1/logs" => {
                assert_eq!(query, "stdout=1&stderr=1&tail=400");
                let said = b"\xff\x1b[1m[   42.1] npx[812]: Code: BGBW-THGW\r\n";
                return (200, Docker::frame(1, said));
            }
            "GET /containers/t3code-2/logs" => {
                let out = Docker::frame(1, b"Code: AAAA-1111\n");
                let err = Docker::frame(2, b"Error: no KVM\n");
                return (200, [out, err].concat());
            }
            "DELETE /containers/t3code-3" => return (404, b"{}".to_vec()),
            "DELETE /volumes/t3code-3" => return (204, Vec::new()),
            _ => return (500, b"{}".to_vec()),
        };
        (200, body.to_string().into_bytes())
    }

    fn frame(stream: u8, said: &[u8]) -> Vec<u8> {
        let length = u32::try_from(said.len()).unwrap().to_be_bytes();
        [&[stream, 0, 0, 0], length.as_slice(), said].concat()
    }

    fn deleted(&self) -> Vec<String> {
        let asked = self.asked.lock().unwrap();
        let deletes = asked.iter().filter(|line| line.starts_with("DELETE"));
        deletes.cloned().collect()
    }

    fn daemon(&self) -> Daemon {
        let dir = self.dir.path().to_str().unwrap();
        let env = [("LOSOS_DOCKER_DIR", dir), ("LOSOS_T3CODE_MACHINES", "2")];
        Daemon::start_plugins(&["t3code"], &env)
    }
}

#[test]
fn the_t3_code_copies_are_read_from_docker() {
    let docker = Docker::start();
    let d = docker.daemon();
    let a = d.admin("GET", "/api/t3code", &Value::Null);
    assert_eq!(a.status, 200, "{}", String::from_utf8_lossy(&a.body));
    let url = "https://accounts.t3.codes/device?user_code=BGBW-THGW";
    assert_eq!(
        a.json(),
        json!({"enabled": true, "blocked": null, "kept": [3], "machines": [
            {"number": 1, "state": "waiting", "code": "BGBW-THGW", "url": url, "problem": null},
            {"number": 2, "state": "failed", "code": null, "url": null, "problem": "Error: no KVM"},
        ]})
    );
    assert!(a.head.to_ascii_lowercase().contains("no-store"));
    // It shows a sign-in code: sections.json says admin.
    assert_eq!(d.person("ada", "GET", "/api/t3code").status, 403);
    assert_eq!(d.person("root", "GET", "/api/t3code").status, 200);
}

#[test]
fn only_a_kept_t3_code_disk_is_deleted() {
    let docker = Docker::start();
    let d = docker.daemon();
    let remove = |body: Value| d.admin("POST", "/api/t3code/remove", &body);
    for bad in [
        json!({}),
        json!({"number": 17}),
        json!({"number": "3/../photos"}),
    ] {
        assert_eq!(remove(bad.clone()).status, 400, "{bad}");
    }
    for refused in [1, 2, 4] {
        assert_eq!(remove(json!({"number": refused})).status, 409, "{refused}");
    }
    assert_eq!(docker.deleted(), Vec::<String>::new());
    let a = remove(json!({"number": 3}));
    assert_eq!((a.status, a.json()), (200, json!({"removed": 3})));
    assert_eq!(
        docker.deleted(),
        ["DELETE /containers/t3code-3", "DELETE /volumes/t3code-3"]
    );
}

#[test]
fn without_docker_the_t3_code_copies_are_unavailable() {
    let none = TempDir::new().unwrap();
    let d = Daemon::start_plugins(
        &["t3code"],
        &[
            ("LOSOS_DOCKER_DIR", none.path().to_str().unwrap()),
            ("LOSOS_T3CODE_MACHINES", "1"),
        ],
    );
    let a = d.admin("GET", "/api/t3code", &Value::Null);
    assert_eq!(a.status, 200);
    assert_eq!(a.json()["machines"][0]["state"], "unavailable");
    let a = d.admin("POST", "/api/t3code/remove", &json!({"number": 3}));
    assert_eq!(a.status, 503);
}
