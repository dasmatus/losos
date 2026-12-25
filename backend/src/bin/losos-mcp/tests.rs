//! Tests of `losos-mcp` against the box's own schema, which its core does
//! not carry, and its files.

use losos_ctl::agents::{Catalogue, GrantFile, Grants};
use losos_ctl::graph_text::GraphText;
use losos_ctl::store::ToolServer;
use losos_mcp_core::lososd::Lososd;
use losos_mcp_core::registry::Registry;
use losos_mcp_core::tools::{Kind, Reach, Tool};

use crate::curl::Curl;
use crate::tag_registry::TagRegistry;

#[test]
fn the_manifest_covers_the_boxs_features() {
    let names: Vec<&str> = Tool::all().iter().map(Tool::name).collect();
    // The store leaves out an MCP server called like one of them.
    assert_eq!(names, ToolServer::Box.tools());
    // The box lists these with the confirmation they need, so a tool of
    // this server's would only hide them.
    for listed in ["tag_area", "tag_ask_stop"] {
        assert!(!names.contains(&listed), "{listed} hides the box's");
        let catalogue = Catalogue::bare();
        assert_eq!(
            catalogue.named(listed).unwrap().kind().word(),
            "destructive"
        );
    }
    // Writes that verify themselves name at least one key, but the
    // ask, whose own receipt is the id, is the exception.
    for tool in Tool::all() {
        if tool.kind() != Kind::Read && tool.name() != "tag_ask" {
            assert!(
                !tool.verify().is_empty(),
                "{} verifies nothing",
                tool.name()
            );
        }
    }
}

#[test]
fn every_field_is_one_of_the_boxs_and_takes_the_tools_arguments() {
    let operations = GraphText::operations();
    for tool in Tool::all() {
        let Reach::Field(field) = tool.reach() else {
            continue;
        };
        let operation = operations.get(field);
        let operation = operation.unwrap_or_else(|| panic!("{}: no field {field}", tool.name()));
        assert_eq!(
            operation.reads(),
            tool.kind() == Kind::Read,
            "{}",
            tool.name()
        );
        let arguments = operation.arguments();
        let taken = arguments["properties"].get("input").unwrap_or(arguments);
        let own = tool.schema()["properties"].as_object();
        for name in own.into_iter().flat_map(serde_json::Map::keys) {
            let known = taken["properties"].get(name).is_some();
            assert!(known, "{}: {field} takes no {name}", tool.name());
        }
        for needed in taken["required"].as_array().unwrap() {
            let asked = tool.schema()["required"].as_array();
            let asked = asked.is_some_and(|names| names.contains(needed));
            assert!(asked, "{}: {field} needs {needed}", tool.name());
        }
    }
}

#[test]
fn a_field_comes_with_its_document_and_arguments() {
    let lososd = Curl::with_token(" token ");
    assert!(lososd.has_token());
    let field = lososd.operation("tagClearanceSet").unwrap();
    // How the core tells that a second try could do the thing twice.
    assert!(
        field.document().starts_with("mutation"),
        "{}",
        field.document()
    );
    assert!(field.arguments()["properties"].get("input").is_some());
    let field = lososd.operation("search").unwrap();
    assert!(!field.document().starts_with("mutation"));
    assert!(field.arguments()["properties"].get("q").is_some());
    assert!(lososd.operation("noSuchField").is_none());
}

#[test]
fn a_blank_token_is_none() {
    assert!(!Curl::with_token(" ").has_token());
}

#[test]
fn a_persons_grants_come_from_their_file() {
    let dir = assert_fs::TempDir::new().unwrap();
    let granted = Grants::default().with_write(true);
    GrantFile::at(dir.path()).set("ada", granted).unwrap();
    let files = TagRegistry::new(GrantFile::at(dir.path()));
    assert_eq!(files.grants("ada"), granted);
    assert_eq!(files.grants("ben"), Grants::default());
}
