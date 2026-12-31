use super::*;

/// Two entries as Mason publishes them, cut to what is read.
fn sample() -> &'static [u8] {
    br#"[
      {"name": "gopls", "languages": ["Go"], "categories": ["LSP"],
       "source": {"id": "pkg:golang/golang.org/x/tools/gopls@v0.21.0"}},
      {"name": "vtsls", "languages": ["TypeScript"], "categories": ["LSP"],
       "source": {"id": "pkg:npm/%40vtsls/language-server@0.3.0", "extra_packages": ["a@1"]}},
      {"name": "black", "languages": ["Python"], "categories": ["Formatter"],
       "source": {"id": "pkg:pypi/black@26.1.0"}},
      {"name": "odd", "categories": ["LSP"], "source": {}}
    ]"#
}

#[test]
fn only_language_servers_are_read() {
    let registry = Registry::read("2026-12-31-day", sample()).unwrap();
    let names: Vec<_> = registry.packages().iter().map(Package::name).collect();
    assert_eq!(names, ["gopls", "vtsls"]);
    assert_eq!(registry.package("vtsls").unwrap().version(), "0.3.0");
    assert!(registry.package("black").is_none());
}

#[test]
fn what_is_kept_reads_the_same() {
    let registry = Registry::read("day", sample()).unwrap();
    let again = Registry::read("day", &registry.kept()).unwrap();
    let both = [&registry, &again].map(|one| alloc::format!("{:?}", one.packages()));
    assert_eq!(both[0], both[1]);
}

#[test]
fn text_that_is_no_registry_is_none() {
    assert!(Registry::read("day", b"<html>").is_none());
}
