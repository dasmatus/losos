//! Someone's AI tools and their computer's backups: the routes each may
//! call, the grants and the confirmation, field by field.

use serde_json::{json, Value};

use super::daemon::Daemon;
use super::login::{self, Client};

#[test]
fn ai_tools_do_by_field_what_was_granted_and_confirmed() {
    let daemon = Daemon::start(&login::start(), "");
    let ada = ("Authorization", Client::Companion.bearer());
    let query = "{ whoami { name admin } recoveryCode { code } peopleList { standalone } }";
    // The empty header is how nginx's `""` can arrive: the host still counts.
    let read = daemon.ask(&[ada, ("X-Forwarded-Host", "")], query);
    assert_eq!(read.status(), 200, "{read:?}");
    let me = json!({ "name": "ada", "admin": false });
    assert_eq!(read.body()["data"]["whoami"], me);
    assert_eq!(read.error("recoveryCode")["extensions"]["agents"], true);
    assert_eq!(read.refused("peopleList"), 403);

    let set = r#"mutation { picturesSettingsSet(input: { blur: "strangers" }) { blur } }"#;
    let refused = daemon.ask(&[ada], set);
    let error = refused.error("picturesSettingsSet");
    assert_eq!(error["extensions"]["agents"], true, "{refused:?}");
    assert!(error["message"].as_str().unwrap().contains("only read"));

    let grants = daemon.dir().path().join("state").join("agent-grants.json");
    std::fs::write(grants, json!({ "ada": { "write": true } }).to_string()).unwrap();
    let done = daemon.ask(&[ada], set);
    assert_eq!(done.body()["errors"], Value::Null, "{done:?}");

    let stop = r#"mutation { tagAskStop(id: "aaaaaaaaaaaaaaaaaaaaaaaa") { __typename } }"#;
    let gate = |confirm: &str| {
        let reply = daemon.ask(&[ada, ("X-Losos-Confirm", confirm)], stop);
        reply.error("tagAskStop")["extensions"]["agents"] == true
    };
    assert!(gate(""));
    assert!(gate("factory_reset"));
    assert!(!gate("tag_ask_stop"));
}

#[test]
fn backups_reach_the_credentials_field_and_no_other() {
    let daemon = Daemon::start(&login::start(), "");
    let ada = [("Authorization", Client::Backups.bearer())];
    let read = daemon.ask(&ada, "{ whoami { name } boxState { mode } }");
    assert_eq!(read.status(), 200, "{read:?}");
    assert_eq!(read.refused("whoami"), 403);
    assert_eq!(read.refused("boxState"), 403);
    let write = r#"mutation { deviceBackups(input: { device: "../x" }) { __typename }
        picturesSettingsSet(input: { blur: "never" }) { blur } }"#;
    let made = daemon.ask(&ada, write);
    // Past the gate, to the handler, which checks the name.
    assert_eq!(made.refused("deviceBackups"), 400, "{made:?}");
    assert_eq!(made.refused("picturesSettingsSet"), 403);
}
