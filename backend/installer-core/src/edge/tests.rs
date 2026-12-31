use super::EdgeChoice;
use crate::target_file::{Firmware, TargetFile};
use alloc::string::String;
use alloc::vec::Vec;

fn stock() -> String {
    TargetFile::build()
        .drives(&["/dev/vdb".into()])
        .tpm(true)
        .tang(Vec::new())
        .firmware(Firmware::Uefi)
        .gpg_keys(&[])
        .mesh_keys(&[])
        .done()
        .render()
}

#[test]
fn a_stock_medium_leaves_the_file_alone() {
    assert_eq!(EdgeChoice::Found.mark(&stock()), stock());
}

#[test]
fn edgeless_keeps_the_rest_of_the_file() {
    let marked = EdgeChoice::Edgeless.mark(&stock());
    assert!(marked.starts_with(stock().strip_suffix("}\n").unwrap()));
    assert!(marked.ends_with("  losos.edgeless = true;\n}\n"));
}

#[test]
fn a_named_edge_is_a_default_and_takes_lib() {
    let marked = EdgeChoice::Named("https://edge.test".into()).mark(&stock());
    assert!(marked.contains("\n{ lib, ... }:\n"), "{marked}");
    assert!(marked.contains("  losos.tpm.enable = true;\n"));
    assert!(marked
        .ends_with("  losos.edgeGateway.registrarUrl = lib.mkDefault \"https://edge.test\";\n}\n"));
}

#[test]
fn a_typed_edgeless_outranks_the_medium() {
    let edge = Some("https://edge.test");
    assert_eq!(EdgeChoice::of(true, edge), Ok(EdgeChoice::Edgeless));
    assert_eq!(
        EdgeChoice::of(false, edge),
        Ok(EdgeChoice::Named("https://edge.test".into()))
    );
    assert_eq!(EdgeChoice::of(false, None), Ok(EdgeChoice::Found));
    assert!(EdgeChoice::of(false, Some("edge.test")).is_err());
}

#[test]
fn only_plain_http_addresses_are_usable() {
    for good in ["https://edge.test", "http://10.0.0.1:8443/a-b_c"] {
        assert!(EdgeChoice::usable(good), "{good}");
    }
    for bad in [
        "",
        "edge.test",
        "https://",
        "https://a\"b",
        "https://${x}",
        "http://a b",
    ] {
        assert!(!EdgeChoice::usable(bad), "{bad}");
    }
}
