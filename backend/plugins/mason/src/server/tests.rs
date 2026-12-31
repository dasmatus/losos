use super::*;
use crate::Registry;

fn package(json: &str) -> Package {
    let registry = Registry::read("day", json.as_bytes()).unwrap();
    registry.packages()[0].clone()
}

#[test]
fn typescript_is_the_compiler_mason_puts_beside_the_server() {
    let mason = package(
        r#"[{"name": "typescript-language-server", "categories": ["LSP"], "source": {
            "id": "pkg:npm/typescript-language-server@6.1.0",
            "extra_packages": ["typescript@6.0.3"]}}]"#,
    );
    let npm = Server::TypeScript.from_npm(&mason);
    assert_eq!(npm, Some(("typescript", "6.0.3".into())));
}

#[test]
fn basedpyright_is_its_build_for_browsers() {
    let mason = package(
        r#"[{"name": "basedpyright", "categories": ["LSP"],
            "source": {"id": "pkg:pypi/basedpyright@1.40.3"}}]"#,
    );
    let npm = Server::Basedpyright.from_npm(&mason);
    assert_eq!(npm, Some(("browser-basedpyright", "1.40.3".into())));
    assert_eq!(Server::TypeScript.from_npm(&mason), None);
}

#[test]
fn a_server_is_known_by_mason_s_name() {
    for server in Server::all() {
        assert_eq!(Server::read(server.name()), Some(server));
    }
    assert_eq!(Server::read("gopls"), None);
}

/// A pull request in every language asks for all of them at once.
#[test]
fn every_server_can_be_fetched_at_the_same_time() {
    let manifest = include_bytes!("../../manifest.json");
    let manifest: serde_json::Value = serde_json::from_slice(manifest).unwrap();
    assert_eq!(manifest["limits"]["jobs"], Server::all().len());
}
