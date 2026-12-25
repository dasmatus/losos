use super::*;
use serde_json::json;

fn read(shown: Option<&Value>) -> (bool, bool) {
    let can = Capabilities::read(shown);
    (can.tools, can.thinking)
}

#[test]
fn a_silent_server_reads_as_tools_without_thinking() {
    assert_eq!(read(None), (true, false));
    assert_eq!(read(Some(&json!({ "error": "no model" }))), (true, false));
    let all = json!({ "capabilities": ["completion", "tools", "thinking"] });
    assert_eq!(read(Some(&all)), (true, true));
    let bare = json!({ "capabilities": ["completion"] });
    assert_eq!(read(Some(&bare)), (false, false));
}
