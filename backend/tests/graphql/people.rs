//! People, guests, the spare key and nobody: what each reaches by field is
//! what they reach by route.

use serde_json::{json, Value};

use super::daemon::Daemon;

#[test]
fn a_person_without_a_section_gets_one_field_and_a_403_for_another() {
    let daemon = Daemon::plain();
    let query = "{ whoami { name } recoveryCode { code } }";
    let reply = daemon.ask(&[("Remote-User", "noa")], query);
    assert_eq!(reply.status(), 200, "{reply:?}");
    assert_eq!(reply.body()["data"], json!({ "whoami": { "name": "noa" } }));
    let error = reply.error("recoveryCode");
    let route = daemon.send("GET", "/api/recovery", &[("Remote-User", "noa")], "");
    assert_eq!(route.status(), 403);
    assert_eq!(error["message"], route.body()["error"]);
    assert_eq!(
        error["extensions"],
        json!({ "section": "admin", "status": 403 })
    );
}

#[test]
fn a_guest_and_a_muted_person_are_held_as_on_the_route() {
    let daemon = Daemon::plain();
    let run = r#"mutation { reportCreate(input: { app: "mail", ref: "x", reason: "spam", note: "" }) { id }
        deviceBackups(input: { device: "laptop" }) { __typename } }"#;
    let guest = daemon.ask(&[("Remote-User", "gus")], run);
    assert_eq!(guest.refused("deviceBackups"), 403, "{guest:?}");
    assert_eq!(guest.error("deviceBackups")["extensions"]["guest"], true);
    assert_ne!(guest.error("reportCreate")["extensions"]["guest"], true);

    let speak = r#"mutation { accountProfileUpdate(input: { about: "hi" }) { name } }"#;
    let eva = [("Remote-User", "eva")];
    let spoken = daemon.ask(&eva, speak);
    assert_eq!(spoken.body()["errors"], Value::Null, "{spoken:?}");
    let mute = r#"mutation { moderationMute(input: { name: "eva" }) { __typename } }"#;
    let refused = daemon.ask(&[("Remote-User", "noa")], mute);
    assert_eq!(refused.refused("moderationMute"), 403, "{refused:?}");
    let muted = daemon.ask(&[("Remote-User", "ada")], mute);
    assert_eq!(muted.body()["errors"], Value::Null, "{muted:?}");
    let spoken = daemon.ask(&eva, speak);
    assert_eq!(spoken.refused("accountProfileUpdate"), 403, "{spoken:?}");

    let suspend = r#"mutation { moderationSuspend(input: { name: "eva" }) { __typename } }"#;
    let suspended = daemon.ask(&[("Remote-User", "ada")], suspend);
    assert_eq!(suspended.body()["errors"], Value::Null, "{suspended:?}");
    let route = daemon.send("GET", "/api/me", &eva, "");
    let graph = daemon.ask(&eva, "{ whoami { name } }");
    assert_eq!(
        (graph.status(), graph.body()),
        (route.status(), route.body())
    );
    assert_eq!(graph.status(), 403);
}

#[test]
fn the_spare_key_is_itself_or_the_person_it_names() {
    let daemon = Daemon::plain();
    let spare = daemon.spare();
    let query = "{ whoami { name spareKey } peopleList { standalone } }";
    let alone = daemon.ask(&[("Authorization", &spare)], query);
    assert_eq!(
        alone.body()["data"]["whoami"]["spareKey"],
        true,
        "{alone:?}"
    );
    assert_eq!(alone.body()["errors"], Value::Null);
    let named = daemon.ask(&[("Authorization", &spare), ("X-Losos-As", "noa")], query);
    assert_eq!(named.body()["data"]["whoami"]["name"], "noa", "{named:?}");
    assert_eq!(named.refused("peopleList"), 403);
    let nobody = daemon.ask(&[("Authorization", &spare), ("X-Losos-As", "zed")], query);
    assert_eq!(nobody.status(), 401, "{nobody:?}");
    // The name means nothing without the key.
    let claimed = daemon.ask(&[("Remote-User", "noa"), ("X-Losos-As", "ada")], query);
    assert_eq!(
        claimed.body()["data"]["whoami"]["name"],
        "noa",
        "{claimed:?}"
    );
}

#[test]
fn nobody_is_refused_as_on_any_route_before_the_query_is_read() {
    let daemon = Daemon::plain();
    let route = daemon.send("GET", "/api/me", &[], "");
    for reply in [
        daemon.ask(&[], "{ whoami { name } }"),
        daemon.look(&[], "{ __schema { queryType { name } } }"),
        daemon.send("POST", "/api/graphql", &[], "not a request"),
        daemon.ask(
            &[("X-Losos-Via-Edge", "1"), ("X-Losos-Edge", "guess")],
            "{ whoami { name } }",
        ),
    ] {
        assert_eq!(
            (reply.status(), reply.body()),
            (401, route.body()),
            "{reply:?}"
        );
    }
    // Someone LosOS Login knows and the people file does not.
    let gone = [("Remote-User", "zed")];
    let route = daemon.send("GET", "/api/me", &gone, "");
    let graph = daemon.ask(&gone, "{ whoami { name } }");
    assert_eq!((graph.status(), graph.body()), (403, route.body()));
}

#[test]
fn a_get_reads_and_never_writes() {
    let daemon = Daemon::plain();
    let ada = [("Remote-User", "ada")];
    let read = daemon.look(&ada, "{ whoami { name } }");
    assert_eq!(read.body()["data"]["whoami"]["name"], "ada", "{read:?}");
    let set = r#"mutation { picturesSettingsSet(input: { blur: "never" }) { blur } }"#;
    assert_eq!(daemon.look(&ada, set).status(), 405);
    let form = [("Remote-User", "ada"), ("Content-Type", "text/plain")];
    let body = json!({ "query": set }).to_string();
    assert_eq!(
        daemon.send("POST", "/api/graphql", &form, &body).status(),
        415
    );
}
