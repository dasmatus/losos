//! Form bodies, and where a form may send the reader back to.

use super::*;
use alloc::{string::ToString, vec};

#[test]
fn forms_decode() {
    let f = form(b"name=a+b&pw=%26%3D%25&x=%zz&x=2");
    assert_eq!(field(&f, "name"), Some("a b"));
    assert_eq!(field(&f, "pw"), Some("&=%"));
    assert_eq!(field(&f, "x"), Some("2"));
    assert_eq!(form(b"t=%"), vec![("t".to_string(), "%".to_string())]);
    assert_eq!(form(b"t=%4"), vec![("t".to_string(), "%4".to_string())]);
    assert_eq!(field(&form("a=%é".as_bytes()), "a"), Some("%é"));
}

#[test]
fn back_stays_on_these_pages() {
    assert_eq!(safe_back(Some("/basic/storage")), "/basic/storage");
    assert_eq!(
        safe_back(Some("/basic/settings/network")),
        "/basic/settings/network"
    );
    for bad in [
        "https://evil/",
        "//evil/basic/",
        "/basic//evil",
        "/basic/\\evil",
        "/api/x",
        "/basic/a b",
        "/basic/\r\nx",
    ] {
        assert_eq!(safe_back(Some(bad)), "/basic/", "{bad}");
    }
    assert_eq!(safe_back(None), "/basic/");
}
