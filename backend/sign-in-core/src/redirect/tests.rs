use super::Target;

fn ok(wanted: &str) -> bool {
    Target::check(wanted, "box.local").is_some()
}

#[test]
fn keeps_paths_and_the_same_name() {
    assert!(ok("/"));
    assert!(ok("/cloud/apps?x=1"));
    assert!(ok("https://box.local/repos/"));
    assert!(ok("https://BOX.local"));
}

#[test]
fn drops_everything_that_leaves_the_box() {
    assert!(!ok(""));
    assert!(!ok("//evil.example/"));
    assert!(!ok("/\\evil.example"));
    assert!(!ok("https://evil.example/"));
    assert!(!ok("https://box.local.evil.example/"));
    assert!(!ok("https://box.local@evil.example/"));
    assert!(!ok("http://box.local/"));
    assert!(!ok("javascript:alert(1)"));
    assert!(!ok("/x\r\nSet-Cookie: a=b"));
    assert!(Target::check("/", "").is_none());
}
