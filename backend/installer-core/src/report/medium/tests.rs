use super::Medium;

#[test]
fn an_empty_credential_is_no_client_id() {
    assert_eq!(Medium::client_id("\n"), None);
    assert_eq!(Medium::client_id("Iv23test\n").as_deref(), Some("Iv23test"));
}

#[test]
fn the_release_goes_before_the_os_release() {
    let stamped = |release| Medium::os_release("ID=nixos\n".into(), release);
    assert_eq!(stamped(Some("v1")), "IMAGE_VERSION=v1\nID=nixos\n");
    assert_eq!(stamped(Some("")), "ID=nixos\n");
    assert_eq!(stamped(None), "ID=nixos\n");
}
