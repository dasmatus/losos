use super::Asset;

#[test]
fn a_path_stays_in_the_folder() {
    assert_eq!(Asset::requested("app.js"), Some("app.js"));
    assert_eq!(Asset::requested("//assets/a.css"), Some("assets/a.css"));
    assert_eq!(Asset::requested(""), Some("install/index.html"));
    assert_eq!(Asset::requested("/"), Some("install/index.html"));
    assert_eq!(Asset::requested("../app.js"), None);
    assert_eq!(Asset::requested("app.js\0"), None);
}

#[test]
fn only_known_extensions_have_a_type() {
    assert_eq!(
        Asset::content_type("JS"),
        Some("text/javascript; charset=utf-8")
    );
    assert_eq!(Asset::content_type("html"), Some(Asset::html()));
    assert_eq!(Asset::content_type("wasm"), Some("application/wasm"));
    assert_eq!(Asset::content_type("map"), None);
}
