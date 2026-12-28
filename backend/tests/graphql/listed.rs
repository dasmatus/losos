//! The document `agentTools` lists for a tool, asked of a real `lososd`: an
//! answer without a field the schema promises would report a write that
//! was made as one that failed.

use serde_json::{json, Value};

use super::daemon::Daemon;

/// The box, and what it lists for Ada.
struct Listed {
    daemon: Daemon,
    tools: Vec<Value>,
}

impl Listed {
    fn start() -> Listed {
        let daemon = Daemon::plain();
        let answer = daemon.send("GET", "/api/agents/tools", &[("Remote-User", "ada")], "");
        let tools = answer.body()["tools"].as_array().unwrap().clone();
        Listed { daemon, tools }
    }

    /// The answer of the tool called `name`, which has to hold no error.
    fn call(&self, name: &str, variables: &Value) -> Value {
        let tool = self.tools.iter().find(|tool| tool["name"] == name);
        let tool = tool.unwrap_or_else(|| panic!("{name} is not listed"));
        let query = &tool["_meta"]["losos/document"];
        let headers = [
            ("Remote-User", "ada"),
            ("Content-Type", "application/json"),
            ("X-Losos-Confirm", name),
        ];
        let body = json!({ "query": query, "variables": variables }).to_string();
        let mut reply = self.daemon.send("POST", "/api/graphql", &headers, &body);
        assert_eq!(reply.body()["errors"], Value::Null, "{name}: {reply:?}");
        let data = reply.body_mut()["data"].as_object_mut().unwrap();
        data.values_mut().next().unwrap().take()
    }
}

#[test]
fn what_tag_keeps_answers_whole() {
    let listed = Listed::start();
    let skill =
        json!({ "slug": "tax", "display": "Tax", "prompt": "Count twice.", "owner": "ada" });
    listed.call("tag_skill", &json!({ "input": skill }));
    let bot = json!({ "slug": "clerk", "display": "Clerk", "clearance": "internal" });
    listed.call("tag_assistant", &json!({ "input": bot }));
    let area = json!({ "kind": "git", "ref": "ada/taxes", "level": "private" });
    listed.call("tag_area", &json!({ "input": area }));
    let ask = json!({ "input": { "question": "why?" } });
    let id = json!({ "id": listed.call("tag_ask", &ask)["id"] });
    listed.call("tag_ask_read", &id);

    let tag = listed.call("tag_view", &json!({}));
    assert_eq!(tag["areas"][0]["ref"], "ada/taxes", "{tag}");
    assert_eq!(tag["jobs"][0]["id"], id["id"], "{tag}");
    listed.call("tag_ask_stop", &id);
    listed.call("tag_skill_remove", &json!({ "slug": "tax" }));
}

#[test]
fn a_persons_own_changes_answer_whole() {
    let listed = Listed::start();
    let about = json!({ "input": { "about": "Counts.", "pronouns": "she/her" } });
    let profile = listed.call("account_profile_update", &about);
    assert_eq!(profile["about"], "Counts.", "{profile}");
    let words = json!({ "title": "Notes", "body": "On engines." });
    listed.call(
        "account_page_update",
        &json!({ "input": { "words": words } }),
    );
    let seen = listed.call("profile_read", &json!({ "name": "ada" }));
    assert_eq!(seen["about"], "Counts.", "{seen}");
    let trust = json!({ "input": { "id": "@eva:box.local", "trusted": true } });
    listed.call("pictures_trust", &trust);
    listed.call("search", &json!({ "q": "engines" }));
}

#[test]
fn an_app_and_a_report_answer_whole() {
    let listed = Listed::start();
    let source = "function App() { return <Page title=\"Beans\"><Text>Soak</Text></Page>; }";
    let draft = json!({ "input": { "name": "Beans", "source": source } });
    let saved = listed.call("user_app_save", &draft);
    let id = &saved["app"]["id"];
    let kept = json!({ "op": "add", "collection": "beans", "value": { "kind": "black" } });
    listed.call("user_app_data_write", &json!({ "id": id, "input": kept }));
    let data = listed.call("user_app_data", &json!({ "id": id }));
    assert_eq!(data["collections"]["beans"][0]["kind"], "black", "{data}");
    listed.call("user_app_read", &json!({ "id": id }));
    listed.call("user_apps", &json!({}));

    let report = json!({ "app": "mail", "about": "eva", "ref": "m1", "reason": "spam" });
    let id = json!({ "id": listed.call("report_create", &json!({ "input": report }))["id"] });
    let log = listed.call("moderation_log", &json!({}));
    assert_eq!(log["reports"][0]["id"], id["id"], "{log}");
    let held = json!({ "input": { "name": "eva", "minutes": 5 } });
    listed.call("moderation_mute", &held);
    listed.call("moderation_log", &json!({}));
    listed.call("moderation_unmute", &json!({ "input": { "name": "eva" } }));
}
