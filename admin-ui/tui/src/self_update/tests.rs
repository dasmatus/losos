use std::path::Path;

use sha2::{Digest, Sha256};

use super::{install, release};
use common::sample_release;

mod common;
mod end_to_end;
mod signed;

#[test]
fn release_urls_follow_the_tag() {
    assert_eq!(
        release::Release::url(release::Release::api_base(), None),
        format!("{}/releases/latest", release::Release::api_base())
    );
    assert_eq!(
        release::Release::url("https://example.test/api///", None),
        "https://example.test/api/releases/latest"
    );
    assert_eq!(
        release::Release::url("https://example.test/api/", Some("v1.2.3")),
        "https://example.test/api/releases/tags/v1.2.3"
    );
}

#[test]
fn assets_must_match_exactly() {
    let good = sample_release(
        "v1.2.3",
        &[
            "losos-linux-x86_64-v1.2.3",
            "losos-linux-x86_64-v1.2.3.sha256",
        ],
    );
    let matched = good.match_assets("linux", "x86_64").unwrap();
    assert_eq!(*matched.binary_name(), "losos-linux-x86_64-v1.2.3");
    assert!(matched.sha256_url().ends_with(".sha256"));
    for names in [
        &["losos-linux-x86_64-v1.2.3.sha256"][..],
        &["losos-linux-x86_64-v1.2.3"][..],
    ] {
        let error = sample_release("v1.2.3", names)
            .match_assets("linux", "x86_64")
            .unwrap_err();
        assert_eq!(error.code(), "losos::self_update::asset");
    }
}

#[test]
fn versions_compare_without_their_v() {
    assert_eq!(release::Release::normalize(" v1.2.3\n"), "1.2.3");
    assert_eq!(release::Release::normalize("V1.2.3"), "1.2.3");
    assert_eq!(release::Release::normalize("vv1.2.3"), "v1.2.3");
    assert!(release::Release::same_version("0.1.0", "v0.1.0"));
    assert!(!release::Release::same_version("0.1.0", "v0.1.1"));
}

#[test]
fn checksums_are_parsed_and_verified() {
    let digest = hex::encode(Sha256::digest(b"payload"));
    assert_eq!(
        release::Release::parse_sha256(&format!("{digest}  losos\n")).unwrap(),
        digest
    );
    assert_eq!(
        release::Release::parse_sha256(&digest.to_ascii_uppercase()).unwrap(),
        digest
    );
    assert!(release::Release::parse_sha256("not a digest").is_err());
    assert!(release::Release::parse_sha256(&digest[..63]).is_err());
    assert!(install::Install::verify_sha256(b"payload", &digest).is_ok());
    assert!(install::Install::verify_sha256(b"payload", &digest.to_ascii_uppercase()).is_ok());
    assert!(install::Install::verify_sha256(b"other", &digest).is_err());
}

#[test]
fn nix_store_installs_are_refused() {
    assert!(install::Install::is_nix_store_path(Path::new(
        "/nix/store/abc-losos/bin/losos"
    )));
    assert!(!install::Install::is_nix_store_path(Path::new(
        "/usr/bin/losos"
    )));
    let error =
        install::Install::check_writable_install(Path::new("/nix/store/abc-losos/bin/losos"))
            .unwrap_err();
    assert_eq!(error.code(), "losos::self_update::nix_store");
    assert!(error.hint().unwrap().contains("nixos-rebuild"));
    let dir = tempfile::tempdir().unwrap();
    let exe = dir.path().join("losos");
    std::fs::write(&exe, b"old").unwrap();
    assert_eq!(
        install::Install::check_writable_install(&exe).unwrap(),
        exe.canonicalize().unwrap()
    );
}

#[test]
fn atomic_replace_swaps_the_file_and_leaves_no_temp() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("losos");
    std::fs::write(&target, b"old").unwrap();
    install::Install::atomic_replace(&target, b"new binary").unwrap();
    assert_eq!(std::fs::read(&target).unwrap(), b"new binary");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&target).unwrap().permissions().mode() & 0o777,
            0o755
        );
    }
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}
