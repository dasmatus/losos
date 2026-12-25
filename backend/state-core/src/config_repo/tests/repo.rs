use super::super::*;
use alloc::string::ToString;

#[test]
fn the_repo_config_derives_its_urls() {
    let repo = RepoConfig {
        owner: "notshared".into(),
        name: "losos-config".into(),
        git_url: "http://127.0.0.1:3000".into(),
        token_file: "/var/lib/losos-repos/admin-token".into(),
        remote_url: None,
    };
    assert_eq!(
        repo.remote(),
        "http://127.0.0.1:3000/notshared/losos-config.git"
    );
    assert_eq!(repo.page_url(), "/repos/notshared/losos-config");
    assert!(repo.via_server());
    let seam = RepoConfig {
        remote_url: Some("/tmp/bare.git".into()),
        ..repo
    };
    assert_eq!(seam.remote(), "/tmp/bare.git");
    assert!(!seam.via_server());
}

fn settings(repo: Option<&str>, remote_url: Option<&str>) -> RepoSettings {
    RepoSettings {
        repo: repo.map(ToString::to_string),
        remote_url: remote_url.map(ToString::to_string),
        ..RepoSettings::default()
    }
}

#[test]
fn the_mirror_is_off_without_a_repository_or_a_remote() {
    for (repo, remote) in [
        (None, None),
        (Some("nobody"), None),
        (Some("/x"), Some(" ")),
    ] {
        assert_eq!(
            RepoConfig::from_settings(settings(repo, remote)),
            None,
            "{repo:?} {remote:?}"
        );
    }
}

#[test]
fn the_mirror_reads_its_settings() {
    let stock = RepoConfig::from_settings(settings(Some("notshared/losos-config"), None)).unwrap();
    assert_eq!(
        (stock.owner.as_str(), stock.name.as_str()),
        ("notshared", "losos-config")
    );
    assert_eq!(stock.git_url, "http://127.0.0.1:3000");
    assert_eq!(stock.token_file, "/var/lib/losos-repos/admin-token");
    let elsewhere = RepoConfig::from_settings(settings(None, Some("/tmp/bare.git"))).unwrap();
    assert_eq!(elsewhere.owner, "local");
    assert_eq!(elsewhere.remote(), "/tmp/bare.git");
    let moved = RepoConfig::from_settings(RepoSettings {
        git_url: Some("http://127.0.0.1:9".into()),
        token_file: Some("/tmp/token".into()),
        ..settings(Some("notshared/losos-config"), None)
    })
    .unwrap();
    assert_eq!(moved.git_url, "http://127.0.0.1:9");
    assert_eq!(moved.token_file, "/tmp/token");
}

#[test]
fn a_follow_keeps_both_of_the_boxs_files() {
    assert_eq!(
        BoxFile::all().map(BoxFile::path),
        ["modules/install-target.nix", "modules/overrides.nix"]
    );
}

#[test]
fn the_box_commits_under_its_own_name() {
    assert_eq!(
        Identity::git_options(),
        ["-c", "user.name=losos", "-c", "user.email=lososd@localhost"]
    );
}
