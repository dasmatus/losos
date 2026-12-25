//! What a field answered goes back in: GraphQL gives every key of an object
//! or an input, and one with no value is null.

use serde_json::{json, Value};

use super::daemon::Daemon;

/// Asks as Ada, with `variables`, and gives the data of an answer with no
/// error in it.
fn asked(daemon: &Daemon, query: &str, variables: &Value) -> Value {
    let headers = [("Remote-User", "ada"), ("Content-Type", "application/json")];
    let body = json!({ "query": query, "variables": variables }).to_string();
    let reply = daemon.send("POST", "/api/graphql", &headers, &body);
    assert_eq!(reply.body()["errors"], Value::Null, "{query}: {reply:?}");
    reply.body()["data"].clone()
}

#[test]
fn password_rules_read_back_are_saved_again() {
    let daemon = Daemon::plain();
    let save =
        "mutation($input: PasswordRulesSetInput!) { passwordRulesSet(input: $input) { script } }";
    let example = "Correct-horse-battery-9";
    let script = "rule \"Long\" { password.len() >= 14 }\nrule \"No name\" { !password.has(name) }";
    asked(
        &daemon,
        save,
        &json!({ "input": { "script": script, "example": example } }),
    );
    let kept = asked(&daemon, "{ passwordRules { script } }", &json!({}))["passwordRules"].take();
    assert_eq!(kept["script"], script);
    asked(
        &daemon,
        save,
        &json!({ "input": { "script": kept["script"], "example": example } }),
    );
    let none = json!({ "input": { "script": "", "example": null } });
    assert_eq!(
        asked(&daemon, save, &none)["passwordRulesSet"]["script"],
        ""
    );
}

#[test]
fn a_null_key_leaves_what_it_names_as_it_was() {
    let daemon = Daemon::plain();
    let grants = "mutation($input: AgentGrantsInput!) { agentGrantsSet(input: $input) { write admin secure } }";
    let write = json!({ "input": { "write": true, "admin": null, "secure": null } });
    asked(&daemon, grants, &write);
    let secure = json!({ "input": { "write": null, "admin": null, "secure": true } });
    let kept = asked(&daemon, grants, &secure);
    assert_eq!(
        kept["agentGrantsSet"],
        json!({ "write": true, "admin": false, "secure": true })
    );
    let pictures = "mutation($input: PicturesSettingsSetInput!) { picturesSettingsSet(input: $input) { blur detailsCheck } }";
    let blur =
        json!({ "input": { "blur": "strangers", "nudityCheck": null, "detailsCheck": null } });
    assert_eq!(
        asked(&daemon, pictures, &blur)["picturesSettingsSet"],
        json!({ "blur": "strangers", "detailsCheck": true })
    );
}

#[test]
fn ones_own_profile_names_the_custom_role() {
    let daemon = Daemon::plain();
    let role =
        r#"mutation { roleSave(input: { name: "Gardeners", sections: ["account"] }) { id } }"#;
    let id = asked(&daemon, role, &json!({}))["roleSave"]["id"].take();
    let give = "mutation($groups: [String!]!) { personAccess(input: { name: \"noa\", groups: $groups }) { groups } }";
    let groups = json!([format!("losos-role-{}", id.as_str().unwrap())]);
    asked(&daemon, give, &json!({ "groups": groups }));
    let change = r#"mutation { accountProfileUpdate(input: { about: "hi", pronouns: null }) { about roleName }
        accountPageUpdate(input: { words: { title: "Beans", body: null }, accolades: null }) { roleName } }"#;
    let reply = daemon.ask(&[("Remote-User", "noa")], change);
    assert_eq!(reply.body()["errors"], Value::Null, "{reply:?}");
    assert_eq!(
        reply.body()["data"],
        json!({
            "accountProfileUpdate": { "about": "hi", "roleName": "Gardeners" },
            "accountPageUpdate": { "roleName": "Gardeners" },
        })
    );
}
