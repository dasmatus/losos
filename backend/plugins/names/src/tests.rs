use super::*;
use alloc::format;

#[test]
fn release_names() {
    for ok in ["a", "immich", "my-app2", &"a".repeat(MAX_RELEASE_CHARS)] {
        assert!(release(ok), "{ok}");
    }
    for bad in [
        "",
        "2app",
        "app-",
        "App",
        "my_app",
        &"a".repeat(MAX_RELEASE_CHARS + 1),
    ] {
        assert!(!release(bad), "{bad}");
    }
}

#[test]
fn store_installs() {
    assert!(StoreInstall::is_id("ins-0123456789abcdef"));
    for bad in ["", "ins-", "0123456789abcdef", "ins-0123456789abcdeg"] {
        assert!(!StoreInstall::is_id(bad), "{bad}");
    }
}

#[test]
fn repo_parts() {
    for ok in ["matus", "site", "a.b_c-d", "X1"] {
        assert!(repo_part(ok), "{ok}");
    }
    for bad in [
        "",
        ".",
        "..",
        "a/b",
        "a b",
        &"a".repeat(MAX_REPO_PART_CHARS + 1),
    ] {
        assert!(!repo_part(bad), "{bad}");
    }
}

#[test]
fn cloud_paths() {
    for ok in ["/", "/Documents", "/Documents/", "/a b/plan.pdf"] {
        assert!(cloud_path(ok), "{ok}");
    }
    for bad in ["", "Documents", "//a", "/a/../b", "/./a", "/a\\b", "/a\nb"] {
        assert!(!cloud_path(bad), "{bad:?}");
    }
    assert!(!cloud_path(&format!("/{}", "a".repeat(MAX_PATH_BYTES))));
}
