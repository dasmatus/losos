//! What the sync worker is told to run.

use losos_store_core::{Launch, StoreItem, StoreKind};

#[test]
fn install_references_translate_to_the_sync_workers_runtimes() {
    let item = |kind, install_ref: &str| {
        StoreItem::build()
            .id("x".into())
            .kind(kind)
            .name("x".into())
            .summary(String::new())
            .source("LosOS".into())
            .publisher("x".into())
            .author(None)
            .author_url(None)
            .verified(None)
            .category(None)
            .install_ref(install_ref.into())
            .icon_url(None)
            .done()
    };
    let runs = |kind, raw: &str| {
        Launch::of(&item(kind, raw))
            .map(|launch| (launch.runtime().as_str(), launch.package().clone()))
    };
    assert_eq!(
        runs(StoreKind::Mcp, "npm:@scope/pkg@1.2.3"),
        Some(("npm", "@scope/pkg@1.2.3".into()))
    );
    assert_eq!(
        runs(StoreKind::Mcp, "pypi:mcp-server-time"),
        Some(("pip", "mcp-server-time".into()))
    );
    assert_eq!(
        runs(StoreKind::Mcp, "local:npx -y local-notes"),
        Some(("npm", "local-notes".into()))
    );
    assert_eq!(
        runs(StoreKind::Mcp, "uvx mcp-server-fetch"),
        Some(("pip", "mcp-server-fetch".into()))
    );
    assert_eq!(
        runs(StoreKind::Mcp, "docker:ghcr.io/acme/mcp:1"),
        Some(("oci", "ghcr.io/acme/mcp:1".into()))
    );
    assert_eq!(runs(StoreKind::Mcp, "https://github.com/acme/mcp"), None);
    assert_eq!(runs(StoreKind::Mcp, "registry:abc"), None);
    assert_eq!(runs(StoreKind::Mcp, "npm:bad name; rm -rf /"), None);
    assert_eq!(
        runs(StoreKind::Service, "postgres:latest"),
        Some(("dockerhub", "docker.io/library/postgres:latest".into()))
    );
    assert_eq!(
        runs(StoreKind::Service, "bitnami/redis"),
        Some(("dockerhub", "docker.io/bitnami/redis:latest".into()))
    );
    assert_eq!(runs(StoreKind::Service, "../../etc:latest"), None);
}

/// The package a reference becomes, or nothing when it is refused.
fn package(kind: StoreKind, install_ref: &str) -> Option<String> {
    let mut item = StoreItem::config("x:x");
    item.set_kind(kind);
    item.set_install_ref(install_ref.into());
    Launch::of(&item).map(|launch| launch.package().clone())
}

#[test]
fn a_package_has_one_shape_per_runtime() {
    for good in [
        "npm:a",
        "npm:@a.b/c_d@1.0.0-rc+1",
        "pypi:Some.Pkg==1!2.0+local",
        "cargo:ripgrep_all@14",
        "docker:localhost/x:latest",
    ] {
        assert!(package(StoreKind::Mcp, good).is_some(), "{good}");
    }
    for bad in [
        "npm:Upper",
        "npm:@scope",
        "npm:@/x",
        "npm:a@",
        "npm:a@1@2",
        "npm:-flag",
        "pypi:a==",
        "pypi:a=1",
        "pypi:a===1",
        "pypi:_a",
        "cargo:a.b",
        "cargo:-a",
        "docker:localhost:5000/x",
        "docker:x@sha256:abc",
        "docker:x:",
        "npm:é",
    ] {
        assert_eq!(package(StoreKind::Mcp, bad), None, "{bad}");
    }
    let long = "a".repeat(64);
    assert!(package(StoreKind::Mcp, &format!("cargo:{long}")).is_some());
    assert!(package(StoreKind::Mcp, &format!("cargo:{long}a")).is_none());
}

#[test]
fn an_image_may_be_pinned_by_its_digest() {
    let digest = "0a".repeat(32);
    let pinned = format!("postgres:17@sha256:{digest}");
    assert_eq!(
        package(StoreKind::Service, &pinned),
        Some(format!("docker.io/library/{pinned}"))
    );
    let upper = pinned.replace("0a", "0A");
    assert_eq!(package(StoreKind::Service, &upper), None);
    let tag = "t".repeat(65);
    assert_eq!(
        package(StoreKind::Service, &format!("postgres:{tag}")),
        None
    );
}
