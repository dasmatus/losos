//! What runs on the box, through the real daemon and an account's Docker
//! that is a Unix socket with canned answers.

use super::*;
use std::os::unix::net::UnixListener;

/// The owner's Docker, with one service of the store up.
fn docker(dir: &Path) {
    std::fs::create_dir_all(dir.join("notshared")).unwrap();
    let socket = UnixListener::bind(dir.join("notshared/docker.sock")).unwrap();
    std::thread::spawn(move || {
        for stream in socket.incoming() {
            let mut stream = stream.unwrap();
            let mut head = [0u8; 4096];
            let read = stream.read(&mut head).unwrap();
            let asked = String::from_utf8_lossy(&head[..read]).into_owned();
            let (status, body) = match asked.split(" HTTP/").next().unwrap() {
                "GET /services?status=true" => (
                    200,
                    json!([{
                        "ID": "one",
                        "Spec": {"Labels": {"com.docker.stack.namespace": "store-ins-0123456789abcdef"}},
                        "ServiceStatus": {"RunningTasks": 1, "DesiredTasks": 1, "CompletedTasks": 0}
                    }]),
                ),
                "GET /tasks" => (200, json!([])),
                _ => (500, Value::Null),
            };
            let body = body.to_string();
            let length = body.len();
            let _ = write!(
                stream,
                "HTTP/1.1 {status} X\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
            );
        }
    });
}

fn record(id: &str, name: &str, values: &Value) -> Value {
    json!({
        "id": id, "itemId": "service:x", "kind": "service", "name": name,
        "source": "Docker Hub", "publisher": "x", "installRef": "x:1", "target": "box",
        "runAs": "notshared", "values": values, "installedAt": "2026-01-01T00:00:00Z"
    })
}

#[test]
fn a_service_is_listed_with_its_state_and_none_of_its_settings() {
    let sockets = TempDir::new().unwrap();
    docker(sockets.path());
    let env = [("LOSOS_DOCKER_DIR", sockets.path().to_str().unwrap())];
    let d = Daemon::start_plugins(&["services"], &env);
    let store = d.dir.path().join("state/store");
    std::fs::create_dir_all(store.join("deploys")).unwrap();
    let up = json!({"port": 13000, "frontPort": 30004, "GF_SECURITY_ADMIN_PASSWORD": "hunter2"});
    let kept = json!({"shares": [], "installed": [
        record("ins-0123456789abcdef", "Grafana", &up),
        record("ins-fedcba9876543210", "Redis", &Value::Null),
    ]});
    std::fs::write(store.join("store.json"), kept.to_string()).unwrap();
    let refused = json!({"phase": "failed", "message": "No such image."}).to_string();
    std::fs::write(store.join("deploys/ins-fedcba9876543210.json"), refused).unwrap();

    let answer = d.admin("GET", "/api/services", &Value::Null);
    let said = String::from_utf8_lossy(&answer.body).into_owned();
    assert_eq!(answer.status, 200, "{said}");
    assert!(!said.contains("hunter2"), "{said}");
    let rows = &answer.json()["services"];
    assert_eq!(
        rows[0],
        json!({
            "key": "service:ins-0123456789abcdef", "kind": "service",
            "id": "ins-0123456789abcdef", "name": "Grafana", "runAs": "notshared",
            "state": "running", "message": null, "frontPort": 30004
        })
    );
    assert_eq!(
        (&rows[1]["state"], &rows[1]["message"]),
        (&json!("failed"), &json!("No such image."))
    );
    assert_eq!(d.person("bob", "GET", "/api/services").status, 403);
    assert_eq!(d.person("root", "GET", "/api/services").status, 200);
}
