use super::*;

#[test]
fn a_speedrun_file_is_a_bundle() {
    let bundle = Bundle::of("speedrun+file:///nix/store/abc-losos.bundle").unwrap();
    assert_eq!(
        bundle.args("/tmp/work").join(" "),
        "bundle extract /nix/store/abc-losos.bundle /tmp/work"
    );
}

#[test]
fn git_repositories_are_not_bundles() {
    for url in [
        "https://github.com/dasmatus/losos.git",
        "file:///nix/store/abc-losos-repo",
        "git://192.168.77.4/losos.git",
        "speedrun+file://losos.bundle",
        "/srv/losos",
    ] {
        assert_eq!(Bundle::of(url), None, "{url}");
    }
}
