use std::sync::Arc;

use ghcr_cache_core::{Artifact, Index, Known, Manifest};

struct Fixture;

impl Fixture {
    fn artifact() -> Arc<Artifact> {
        let body = format!(
            r#"{{"layers":[{{"digest":"sha256:{}","size":16,"annotations":{{"org.opencontainers.image.title":"bbbb.nar.zst"}}}}]}}"#,
            "0".repeat(64)
        );
        let manifest = Manifest::parse(body.as_bytes()).expect("a manifest");
        let artifact = Artifact::from_published("aaaa", "URL: nar/bbbb.nar.zst\n", &manifest);
        Arc::new(artifact.expect("a usable narinfo"))
    }
}

#[test]
fn answers_expire_and_can_be_forgotten() {
    let mut index = Index::new(10);
    index.remember("gone", Known::Absent, 100, 160);
    assert_eq!(index.find("gone", 159), Some(Known::Absent));
    assert_eq!(index.find("gone", 160), None);
    index.remember("here", Known::Published(Fixture::artifact()), 100, 200);
    assert_eq!(index.published(), 1);
    index.forget("here");
    assert_eq!(index.find("here", 100), None);
}

#[test]
fn a_full_index_gives_up_misses_before_published_paths() {
    let mut index = Index::new(3);
    index.remember("here", Known::Published(Fixture::artifact()), 0, 1000);
    index.remember("miss-one", Known::Absent, 0, 1000);
    index.remember("miss-two", Known::Absent, 0, 1000);
    index.remember("miss-three", Known::Absent, 0, 1000);
    assert!(index.find("here", 1).is_some());
    assert!(index.find("miss-one", 1).is_none());
    assert!(index.find("miss-three", 1).is_some());
}
