use super::SocketScan;
use alloc::{format, string::String};
use serde_json::json;

fn refused(doc: &serde_json::Value) -> String {
    match SocketScan(doc).check() {
        Err(r) => r.value().clone(),
        Ok(()) => panic!("not refused: {doc}"),
    }
}

#[test]
fn a_plain_app_passes() {
    let doc = json!({
        "services": { "web": {
            "image": "nginx",
            "volumes": ["data:/data", "./site:/usr/share/nginx/html:ro"],
            "environment": { "PORT": "8080" },
            "command": ["nginx", "-g", "daemon off;"]
        }},
        "volumes": { "data": {} }
    });
    assert!(SocketScan(&doc).check().is_ok());
}

#[test]
fn every_socket_mount_is_refused() {
    for source in [
        "/var/run/docker.sock",
        "/run/docker.sock",
        "/run/user/1000/podman/podman.sock",
        "/run/podman",
        "/run/containerd/containerd.sock",
        "/run/losos-docker/shared/docker.sock",
        "/run/k3s/containerd/containerd.sock",
        "/RUN/DOCKER.SOCK",
    ] {
        let short = json!({ "services": { "a": { "volumes": [format!("{source}:/s")] } } });
        assert!(refused(&short).contains("container engine"), "{source}");
        let long = json!({ "services": { "a": { "volumes": [
            { "type": "bind", "source": source, "target": "/s" }
        ] } } });
        assert!(
            refused(&long).contains("volumes under a under services"),
            "{source}"
        );
    }
}

#[test]
fn engine_addresses_are_refused_in_maps_and_lists() {
    let map = json!({ "services": { "a": { "environment": { "DOCKER_HOST": "unix:///x" } } } });
    assert!(refused(&map).contains("DOCKER_HOST"));
    let list = json!({ "services": { "a": { "environment": ["container_host=ssh://b"] } } });
    assert!(refused(&list).contains("CONTAINER_HOST"));
    let bare = json!({ "services": { "a": { "environment": ["PODMAN_HOST"] } } });
    assert!(refused(&bare).contains("PODMAN_HOST"));
    let tcp = json!({ "services": { "a": { "command": "curl http://172.17.0.1:2375/info" } } });
    assert!(refused(&tcp).contains(":2375"));
}

#[test]
fn hiding_places_are_read_too() {
    for doc in [
        json!({ "x-extra": { "deep": ["/var/run/docker.sock"] } }),
        json!({ "services": { "a": { "labels": { "x": "/run/docker.sock" } } } }),
        json!({ "configs": { "c": { "file": "/run/podman/podman.sock" } } }),
        json!({ "services": { "/var/run/docker.sock": {} } }),
    ] {
        refused(&doc);
    }
}
