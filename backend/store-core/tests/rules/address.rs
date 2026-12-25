//! Which addresses may be fetched.

use losos_store_core::{CatalogueUrl, RegistryFile, ServiceQuery};

#[test]
fn only_allowlisted_https_hosts_may_be_fetched() {
    for good in [
        RegistryFile::Entries.url(),
        RegistryFile::Messages.url(),
        &ServiceQuery::Redis.url(),
    ] {
        assert!(CatalogueUrl::check(good).is_ok(), "{good}");
    }
    for bad in [
        "http://hub.docker.com/v2/search/repositories/",
        "https://www.mcphub.ai/api/servers",
        "https://127.0.0.1/api",
        "https://localhost/api",
        "https://192.168.1.1/api",
        "https://hub.docker.com@evil.example/x",
        "https://evil.example/x",
        "file:///etc/passwd",
    ] {
        assert!(CatalogueUrl::check(bad).is_err(), "{bad}");
    }
}
