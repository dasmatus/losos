//! The T3 Code machine, through the real daemon and a Docker that is
//! a Unix socket with canned answers.

use super::*;
use std::os::unix::net::UnixListener;
use std::sync::{Arc, Mutex};

#[path = "t3code_edge.rs"]
mod edge;
#[path = "t3code_env.rs"]
mod env;

/// The mesh's Docker with the machine up and its disk.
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
        let (path, query) = line.split_once('?').unwrap_or((line, ""));
        match path {
            "GET /containers/t3code/json" => {
                let seen = json!({"State": {"Status": "running"}});
                (200, seen.to_string().into_bytes())
            }
            "GET /volumes/t3code" => (200, b"{}".to_vec()),
            "GET /containers/t3code/logs" => {
                assert_eq!(query, "stdout=1&stderr=1&tail=400");
                let said = b"[   42.1] losos-t3code[812]: listening on 0.0.0.0:80\r\n";
                (200, Docker::frame(1, said))
            }
            "DELETE /containers/t3code" => (404, b"{}".to_vec()),
            "DELETE /volumes/t3code" => (204, Vec::new()),
            _ => (500, b"{}".to_vec()),
        }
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

    fn daemon(&self, enabled: &str) -> Daemon {
        let dir = self.dir.path().to_str().unwrap();
        let env = [("LOSOS_DOCKER_DIR", dir), ("LOSOS_T3CODE", enabled)];
        Daemon::start_plugins(&["t3code"], &env)
    }
}

#[test]
fn the_t3_code_machine_is_read_from_docker() {
    let docker = Docker::start();
    let d = docker.daemon("1");
    let a = d.admin("GET", "/api/t3code", &Value::Null);
    assert_eq!(a.status, 200, "{}", String::from_utf8_lossy(&a.body));
    let machine = json!({"state": "ready", "problem": null});
    assert_eq!(
        a.json(),
        json!({"enabled": true, "blocked": null, "machine": machine, "kept": false})
    );
    assert_eq!(d.person("ada", "GET", "/api/t3code").status, 403);
    assert_eq!(d.person("root", "GET", "/api/t3code").status, 200);
}

#[test]
fn the_disk_of_t3_code_is_deleted_only_once_it_is_off() {
    let docker = Docker::start();
    let on = docker.daemon("1");
    let refused = on.admin("POST", "/api/t3code/remove", &json!({}));
    assert_eq!(refused.status, 409);
    assert_eq!(docker.deleted(), Vec::<String>::new());
    let off = docker.daemon("");
    let a = off.admin("GET", "/api/t3code", &Value::Null);
    let left = json!({"enabled": false, "blocked": null, "machine": null, "kept": true});
    assert_eq!((a.status, a.json()), (200, left));
    let a = off.admin("POST", "/api/t3code/remove", &json!({}));
    assert_eq!((a.status, a.json()), (200, json!({"removed": true})));
    assert_eq!(
        docker.deleted(),
        ["DELETE /containers/t3code", "DELETE /volumes/t3code"]
    );
}

#[test]
fn without_docker_the_t3_code_machine_is_unavailable() {
    let none = TempDir::new().unwrap();
    let dir = none.path().to_str().unwrap();
    let start = |enabled| {
        let env = [("LOSOS_DOCKER_DIR", dir), ("LOSOS_T3CODE", enabled)];
        Daemon::start_plugins(&["t3code"], &env)
    };
    let a = start("1").admin("GET", "/api/t3code", &Value::Null);
    assert_eq!(
        (a.status, &a.json()["machine"]["state"]),
        (200, &json!("unavailable"))
    );
    let a = start("").admin("POST", "/api/t3code/remove", &json!({}));
    assert_eq!(a.status, 503);
}
