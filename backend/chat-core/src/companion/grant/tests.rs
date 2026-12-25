use super::{Client, ClientIds, Grant};
use serde_json::{json, Value};

fn active(client: &str) -> Value {
    json!({
        "active": true,
        "client_id": client,
        "exp": 2_000,
        "iat": 1_000,
        "iss": "https://mattbox.local/auth",
        "scope": "openid profile offline_access",
        "sub": "591cb911-c903-418e-8695-1661716b8f70",
        "username": "matus",
    })
}

fn judge(answer: &Value, now_secs: i64) -> Option<(Grant, u64)> {
    let clients = ClientIds {
        companion: "losos-companion",
        backups: "losos-backups",
        tui: "losos-tui",
    };
    Grant::judge(answer, now_secs, &clients, &|name| {
        name.bytes().all(|byte| byte.is_ascii_lowercase())
    })
}

#[test]
fn an_active_companion_token_names_its_person() {
    let (grant, left) = judge(&active("losos-companion"), 1_500).unwrap();
    assert_eq!(grant.person, "matus");
    assert_eq!(grant.client, Client::Companion);
    assert_eq!(left, 500);
}

#[test]
fn a_backups_token_says_it_is_the_backups() {
    let (grant, _) = judge(&active("losos-backups"), 1_500).unwrap();
    assert_eq!(grant.person, "matus");
    assert_eq!(grant.client, Client::Backups);
}

#[test]
fn a_terminal_token_is_the_person_who_approved_it() {
    let (grant, _) = judge(&active("losos-tui"), 1_500).unwrap();
    assert_eq!(grant.person, "matus");
    assert_eq!(grant.client, Client::Tui);
}

#[test]
fn another_clients_token_an_old_one_or_an_inactive_one_is_nobody() {
    assert_eq!(judge(&active("gitlab"), 1_500), None);
    assert_eq!(judge(&active("losos-companion"), 2_000), None);
    assert_eq!(judge(&json!({ "active": false }), 1_500), None);
    let mut odd = active("losos-companion");
    odd["username"] = json!("Matus Smith");
    assert_eq!(judge(&odd, 1_500), None);
    let mut nameless = active("losos-companion");
    nameless.as_object_mut().unwrap().remove("username");
    assert_eq!(judge(&nameless, 1_500), None);
}
