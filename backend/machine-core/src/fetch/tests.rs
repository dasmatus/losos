use super::FetchPlan;
use crate::paths::Paths;

#[test]
fn the_download_goes_on_and_never_leaves_https() {
    let paths = Paths::in_container();
    let fetch = FetchPlan {
        paths: &paths,
        room: 77,
    };
    let words = fetch.curl("https://a.example/x.qcow2").words().join(" ");
    assert!(words.contains("--proto =https --proto-redir =https"));
    assert!(words.contains("--continue-at - --output /disk/fetch.part --max-filesize 77 --"));
    assert!(words.ends_with("-- https://a.example/x.qcow2"));
}

#[test]
fn a_container_image_is_copied_and_its_disk_is_unpacked() {
    let paths = Paths::in_container();
    let fetch = FetchPlan {
        paths: &paths,
        room: 77,
    };
    assert_eq!(
        fetch.layers("docker://a.example/x").words().join(" "),
        "--insecure-policy copy --quiet docker://a.example/x dir:/disk/layers"
    );
    assert_eq!(
        FetchPlan::extract("/disk/layers/ab", "disk/x")
            .words()
            .join(" "),
        "--extract --to-stdout --file /disk/layers/ab -- disk/x"
    );
    let listed = b"etc/passwd\ndisk/\n./disk/x.img\n";
    assert_eq!(FetchPlan::disk_in(listed).as_deref(), Some("./disk/x.img"));
    assert_eq!(FetchPlan::disk_in(b"disk/\n"), None);
}

#[test]
fn a_layers_disk_is_the_file_under_disk() {
    assert!(FetchPlan::is_disk("disk/losos.qcow2"));
    assert!(FetchPlan::is_disk("./disk/losos.qcow2"));
    assert!(!FetchPlan::is_disk("disk/") && !FetchPlan::is_disk("etc/passwd"));
}
