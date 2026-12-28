use super::Record;

#[test]
fn release_names_are_dns_labels() {
    assert!(Record::check_release("jellyfin").is_ok());
    assert!(Record::check_release("my-app-2").is_ok());
    let long = "a".repeat(losos_names::MAX_RELEASE_CHARS + 1);
    for bad in ["", "2app", "App", "app-", "a_b", &long] {
        assert!(Record::check_release(bad).is_err(), "{bad}");
    }
}
