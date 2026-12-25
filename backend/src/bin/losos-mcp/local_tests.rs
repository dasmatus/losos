//! Tests of who may call the tools this server answers itself.

use losos_ctl::agents::{GrantFile, Grants, Refusal};
use serde_json::{json, Value};

use crate::local::Local;
use crate::tools::Tool;
use crate::trouble::Trouble;

/// Whether `me` may call the tool `name`, with `write` granted or not.
fn permit(name: &str, me: &Value, write: bool, args: &Value) -> Result<(), Trouble> {
    let dir = assert_fs::TempDir::new().unwrap();
    let file = GrantFile::at(dir.path());
    let grants = Grants::default().with_write(write);
    file.set("ada", grants).unwrap();
    let tools = Tool::all();
    let tool = tools.iter().find(|tool| tool.name() == name).unwrap();
    Local::of(me, args, &file)?.permit(tool)
}

fn agent() -> Value {
    json!({ "name": "ada", "admin": false, "companion": true })
}

#[test]
fn an_ai_tool_registers_an_mcp_only_when_granted() {
    let refused = permit("mcp_install", &agent(), false, &json!({})).unwrap_err();
    assert_eq!(refused.sentence(), Refusal::ReadOnly.sentence());
    assert!(refused.sentence().contains("your AI tools only read"));
    assert_eq!(permit("mcp_install", &agent(), true, &json!({})), Ok(()));
    assert_eq!(permit("mcp_list", &agent(), false, &json!({})), Ok(()));
}

#[test]
fn an_ai_tool_removes_an_mcp_only_when_granted_and_confirmed() {
    let confirmed = json!({ "slug": "files", "confirm": "mcp_remove" });
    let refused = permit("mcp_remove", &agent(), false, &confirmed).unwrap_err();
    assert_eq!(refused.sentence(), Refusal::ReadOnly.sentence());
    for args in [
        json!({ "slug": "files" }),
        json!({ "slug": "files", "confirm": "yes" }),
    ] {
        let refused = permit("mcp_remove", &agent(), true, &args).unwrap_err();
        assert!(refused.sentence().contains("cannot be undone"));
    }
    assert_eq!(permit("mcp_remove", &agent(), true, &confirmed), Ok(()));
}

#[test]
fn a_persons_own_token_needs_no_grant() {
    let ada = json!({ "name": "ada", "admin": true, "companion": false });
    assert_eq!(permit("mcp_install", &ada, false, &json!({})), Ok(()));
    let nobody = json!({ "name": null, "admin": false });
    assert!(permit("mcp_install", &nobody, false, &json!({})).is_err());
}

#[test]
fn the_removal_asks_for_its_confirmation() {
    let tools = Tool::all();
    let remove = tools
        .iter()
        .find(|tool| tool.name() == "mcp_remove")
        .unwrap();
    assert_eq!(
        remove.schema()["properties"]["confirm"]["const"],
        "mcp_remove"
    );
    assert_eq!(remove.schema()["required"], json!(["slug", "confirm"]));
}
