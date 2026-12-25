use super::*;
use crate::envelope::Answer;

#[test]
fn hostnames_become_device_names() {
    assert_eq!(device_name("jana-laptop\n"), "jana-laptop");
    assert_eq!(device_name("a/b:c"), "a-b-c");
    assert_eq!(device_name("  "), "computer");
    assert_eq!(device_name(&"x".repeat(60)).len(), 48);
}

#[test]
fn the_files_address_follows_the_box_address() {
    let https = url::Url::parse("https://box.local").unwrap();
    assert_eq!(
        dav_location(&https, "notshared", "/remote.php/dav/files/notshared/"),
        "davs://notshared@box.local/remote.php/dav/files/notshared/"
    );
    let http = url::Url::parse("http://192.168.1.4:8080").unwrap();
    assert_eq!(
        dav_location(&http, "u", "/p/"),
        "dav://u@192.168.1.4:8080/p/"
    );
    assert_eq!(git_authority(&http), "192.168.1.4:8080");
    assert_eq!(git_authority(&https), "box.local");
}

#[test]
fn realms_are_read_off_the_challenge() {
    assert_eq!(
        realm(r#"Basic realm="LosOS Cloud", charset="UTF-8""#).as_deref(),
        Some("LosOS Cloud")
    );
    assert_eq!(realm("Basic realm=Plain").as_deref(), Some("Plain"));
    assert_eq!(realm("Bearer"), None);
}

#[test]
fn helpers_are_quoted_for_the_shell() {
    assert_eq!(shell_quote("/usr/bin/losos"), "/usr/bin/losos");
    assert_eq!(shell_quote("/home/a b/losos"), "'/home/a b/losos'");
    assert_eq!(shell_quote("/x/it's"), r"'/x/it'\''s'");
}

#[test]
fn base64_matches_the_rfc() {
    assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    assert_eq!(base64(b"fooba"), "Zm9vYmE=");
    assert_eq!(base64(b"foob"), "Zm9vYg==");
}

#[test]
fn bookmarks_are_added_once() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("gtk-3.0/bookmarks");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "file:///home/me/Music").unwrap();
    add_bookmark(&file, "davs://u@box.local/p/").unwrap();
    add_bookmark(&file, "davs://u@box.local/p/").unwrap();
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        "file:///home/me/Music\ndavs://u@box.local/p/ LosOS Cloud\n"
    );
}

/// A box from before the GraphQL API.
struct OldBox;

impl Transport for OldBox {
    fn request(&self, _method: &str, _path: &str, _body: serde_json::Value) -> Result<Answer> {
        Ok(Answer::build()
            .status(404)
            .body(serde_json::json!({ "error": "no such route" }))
            .sealed(false)
            .done())
    }
}

#[test]
fn an_older_box_is_named_as_the_reason() {
    crate::i18n::with_locale(crate::i18n::Locale::En, || {
        for service in [Service::Cloud, Service::Repos] {
            let refused = service.mint(&OldBox, "laptop").unwrap_err();
            assert_eq!(refused.code(), "losos::box");
            assert!(refused.message().contains("older"), "{}", refused.message());
        }
    });
}
