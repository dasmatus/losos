use ghcr_cache_core::{Artifact, Challenge, Manifest};

struct Published;

impl Published {
    fn manifest() -> Manifest {
        let body = format!(
            r#"{{"schemaVersion":2,"layers":[
              {{"digest":"sha256:{}","size":9,"annotations":{{"org.opencontainers.image.title":"aaaa.narinfo"}}}},
              {{"digest":"sha256:{}","size":16,"annotations":{{"org.opencontainers.image.title":"bbbb.nar.zst"}}}},
              {{"digest":"sha256:../../token","size":1,"annotations":{{"org.opencontainers.image.title":"cccc.nar.zst"}}}},
              {{"digest":"sha256:{}","size":2}}]}}"#,
            "0".repeat(64),
            "1".repeat(64),
            "2".repeat(64)
        );
        Manifest::parse(body.as_bytes()).expect("a manifest")
    }
}

#[test]
fn a_manifest_finds_layers_by_file_name() {
    let manifest = Published::manifest();
    let nar = manifest.layer("bbbb.nar.zst").expect("the NAR layer");
    assert_eq!(nar.size(), 16);
    assert!(nar.digest().ends_with("1111"));
    assert!(
        manifest.layer("cccc.nar.zst").is_none(),
        "a digest that is no digest"
    );
    assert!(manifest.layer("other.nar").is_none());
    assert!(Manifest::parse(b"<html>").is_none());
}

#[test]
fn an_artifact_rewrites_only_the_url() {
    let narinfo = "StorePath: /nix/store/aaaa-hello\nURL: nar/bbbb.nar.zst\nSig: losos-1:AAAA\n";
    let artifact =
        Artifact::from_published("aaaa", narinfo, &Published::manifest()).expect("an artifact");
    assert_eq!(artifact.nar_name(), "bbbb.nar.zst");
    assert_eq!(artifact.nar_size(), 16);
    assert_eq!(
        artifact.narinfo(),
        "StorePath: /nix/store/aaaa-hello\nURL: nar/aaaa/bbbb.nar.zst\nSig: losos-1:AAAA\n"
    );
}

#[test]
fn a_narinfo_naming_a_nar_that_was_not_published_is_no_artifact() {
    let manifest = Published::manifest();
    for narinfo in ["StorePath: x\n", "URL: nar/dddd.nar.zst\n"] {
        assert!(Artifact::from_published("aaaa", narinfo, &manifest).is_none());
    }
}

#[test]
fn a_challenge_names_its_token_address() {
    let header = r#"Bearer realm="https://ghcr.io/token",service="ghcr.io",scope="repository:dasmatus/losos/nix-cache:pull""#;
    assert_eq!(
        Challenge::token_url(header).as_deref(),
        Some(
            "https://ghcr.io/token?service=ghcr.io&scope=repository:dasmatus/losos/nix-cache:pull"
        )
    );
    assert!(Challenge::token_url("Basic realm=\"x\"").is_none());
    assert_eq!(
        Challenge::token(br#"{"token":"abc"}"#).as_deref(),
        Some("abc")
    );
    assert!(Challenge::token(b"{}").is_none());
}
