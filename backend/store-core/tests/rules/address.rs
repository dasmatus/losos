//! Which addresses may be fetched.

use losos_store_core::{CatalogueUrl, RegistryFile};

#[test]
fn only_allowlisted_https_hosts_may_be_fetched() {
    for good in [RegistryFile::Entries.url(), RegistryFile::Messages.url()] {
        assert!(CatalogueUrl::check(good).is_ok(), "{good}");
    }
    for bad in [
        "http://raw.githubusercontent.com/x",
        "https://www.mcphub.ai/api/servers",
        "https://hub.docker.com/v2/search/repositories/",
        "https://127.0.0.1/api",
        "https://localhost/api",
        "https://192.168.1.1/api",
        "https://api.github.com@evil.example/x",
        "https://evil.example/x",
        "file:///etc/passwd",
    ] {
        assert!(CatalogueUrl::check(bad).is_err(), "{bad}");
    }
}
