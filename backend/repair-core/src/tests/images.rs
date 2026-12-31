//! Private registries never reach OpenCode.

use alloc::string::ToString;

use serde_json::{json, Value};

use crate::{Images, Kept, Probe, Registry, Reply};

fn app(image: &str) -> Value {
    json!({ "services": { "web": { "image": "nginx:1" }, "other": { "image": image } } })
}

fn kept(image: &str) -> &'static str {
    match Images::of(&app(image)) {
        Ok(_) => "public so far",
        Err(kept) => kept.code(),
    }
}

#[test]
fn one_image_from_an_unlisted_registry_keeps_the_whole_service() {
    for image in [
        "registry.example.com/team/app:1",
        "localhost/app",
        "localhost:5000/app:1",
        "127.0.0.1:5000/app",
        "192.168.1.9/app:2",
        "[fd00::1]:5000/app",
        "nas.local/app",
        "ghcr.io:8443/a/b",
        "docker.io.example.com/a/b",
        "ghcr.io.evil.test/a/b",
        "1234.dkr.ecr.eu-central-1.amazonaws.com/app:1",
        "europe-docker.pkg.dev/project/repo/app",
        "myteam.azurecr.io/app",
        "GHCR.io/a/b",
        "user:pass@ghcr.io/a/b",
        "https://ghcr.io/a/b",
        "ghcr.io/../a",
        "ghcr.io//a",
        "${REGISTRY}/app",
        "nginx:${TAG}",
        "",
        " nginx",
    ] {
        assert_eq!(kept(image), "privateRegistry", "{image}");
    }
}

#[test]
fn images_made_on_the_box_are_kept_too() {
    assert_eq!(kept("losos-held:0123"), "localImage");
    let built = json!({ "services": { "web": { "build": ".", "image": "nginx" } } });
    assert_eq!(Images::of(&built).unwrap_err().code(), "localImage");
    let brought = json!({
        "services": { "web": { "image": "nginx" } },
        "x-losos": { "images": ["/nix/store/x"] },
    });
    assert_eq!(Images::of(&brought).unwrap_err().code(), "localImage");
}

#[test]
fn a_file_without_images_is_kept() {
    for compose in [
        json!(null),
        json!({}),
        json!({ "services": {} }),
        json!({ "services": { "web": {} } }),
        json!({ "services": { "web": { "image": 7 } } }),
    ] {
        assert_eq!(Images::of(&compose), Err(Kept::NoImages), "{compose}");
    }
}

#[test]
fn public_images_are_read_as_docker_reads_them() {
    let read = |image: &str| {
        let images = Images::of(&json!({ "services": { "web": { "image": image } } })).unwrap();
        let one = &images[0];
        (
            one.registry(),
            one.repository().to_string(),
            one.tag().to_string(),
        )
    };
    let hub = Registry::DockerHub;
    assert_eq!(
        read("postgres"),
        (hub, "library/postgres".into(), "latest".into())
    );
    assert_eq!(read("docker.io/a/b:2"), (hub, "a/b".into(), "2".into()));
    assert_eq!(
        read("ghcr.io/a/b/c:v1@sha256:ab"),
        (Registry::GitHub, "a/b/c".into(), "sha256:ab".into())
    );
}

/// What the registry of `ghcr.io/team/app` says, step by step.
fn verdict(first: &Reply, last: &Reply) -> Result<(), Kept> {
    let images =
        Images::of(&json!({ "services": { "web": { "image": "ghcr.io/team/app:1" } } })).unwrap();
    let probe = Probe::of(&images[0]);
    assert_eq!(
        probe.first().url(),
        "https://ghcr.io/v2/team/app/tags/list?n=1"
    );
    match probe.token(first)? {
        None => Ok(()),
        Some(ask) => {
            assert_eq!(
                ask.url(),
                "https://ghcr.io/token?service=ghcr.io&scope=repository:team/app:pull"
            );
            assert_eq!(probe.again("abc")?.token().as_deref(), Some("abc"));
            probe.verdict(last)
        }
    }
}

fn challenge(realm: &str) -> Reply {
    let text = alloc::format!("Bearer realm=\"{realm}\",service=\"ghcr.io\",scope=\"x\"");
    Reply::new(401, text)
}

fn status(status: u16) -> Reply {
    Reply::new(status, "".into())
}

#[test]
fn only_a_list_anyone_can_read_proves_an_image_public() {
    let ghcr = challenge("https://ghcr.io/token");
    assert_eq!(verdict(&status(200), &status(0)), Ok(()));
    assert_eq!(verdict(&ghcr, &status(200)), Ok(()));
    let image = || "ghcr.io/team/app".to_string();
    for refused in [401, 403, 404] {
        assert_eq!(
            verdict(&ghcr, &status(refused)),
            Err(Kept::NeedsAccount(image()))
        );
    }
    for unclear in [0, 302, 429, 500, 503] {
        assert_eq!(
            verdict(&ghcr, &status(unclear)),
            Err(Kept::Unproven(image()))
        );
        assert_eq!(
            verdict(&status(unclear), &status(200)),
            Err(Kept::Unproven(image()))
        );
    }
}

#[test]
fn a_token_comes_only_from_the_registry_itself() {
    for realm in [
        "http://ghcr.io/token",
        "https://ghcr.io.evil.test/token",
        "https://evil.test/token",
        "https://user@ghcr.io/token",
        "https://ghcr.io/token?x=1&y",
        "",
    ] {
        let first = challenge(realm);
        assert!(
            matches!(verdict(&first, &status(200)), Err(Kept::NeedsAccount(_))),
            "{realm}"
        );
    }
    let basic = Reply::new(401, "Basic realm=\"https://ghcr.io/token\"".into());
    assert!(verdict(&basic, &status(200)).is_err());
    assert!(verdict(&status(401), &status(200)).is_err());
}
