//! The account a Docker Hub service runs as: the owner's by default,
//! `shared` and `kindashared` only while their side is open, anything else
//! refused before a record is written.

use losos_ctl::apps::RunAs;
use losos_ctl::fake::FakeLosos;
use losos_ctl::overrides::{Overrides, Patch};
use losos_ctl::store::{self, Accounts, Closed, InstallRequest, Invalid, Unavailable};
use serde_json::{json, Value};

/// A fake box with the three switches the two sides read.
fn box_sharing(storage: bool, cluster: bool, locally: bool) -> FakeLosos {
    let mut fake = FakeLosos::new();
    let lines = Patch::new("sharingMyStorage", storage).into_lines(&fake.config);
    let lines = Patch::new("cluster.enable", cluster).into_lines(&lines);
    fake.config = Patch::new("sharingLocally", locally).into_lines(&lines);
    fake
}

fn service(run_as: Option<&str>) -> Value {
    let mut doc = json!({ "itemId": "service:dockerhub:postgres", "target": "box" });
    if let Some(account) = run_as {
        doc["runAs"] = json!(account);
    }
    doc
}

fn install(fake: &mut FakeLosos, doc: &Value) -> anyhow::Result<store::StoreInstalled> {
    let request = InstallRequest::parse(doc).map_err(anyhow::Error::new)?;
    store::cmd_install(fake, &request, true)
}

#[test]
fn a_service_runs_as_the_owner_unless_told_otherwise() {
    let mut fake = box_sharing(false, false, false);
    let record = install(&mut fake, &service(None)).unwrap();
    assert_eq!(record.run_as, Some(RunAs::Notshared));
    let written = serde_json::to_value(&fake.store.installed[0]).unwrap();
    assert_eq!(written["runAs"], "notshared");
}

#[test]
fn a_closed_side_is_a_conflict_with_its_reason_and_writes_nothing() {
    let mut fake = box_sharing(true, false, false);
    for (account, reason) in [
        ("shared", Unavailable::SharedSideOff),
        ("kindashared", Unavailable::SharingLocallyOff),
    ] {
        let refused = install(&mut fake, &service(Some(account))).unwrap_err();
        let closed = refused.downcast_ref::<Closed>().expect("a 409");
        assert_eq!(*closed, Closed::Account(reason));
        assert_eq!(closed.reason(), Some(reason.as_str()));
    }
    assert_eq!(
        fake.store.installed,
        [] as [losos_ctl::store::StoreInstalled; 0]
    );
}

#[test]
fn an_open_side_takes_its_service() {
    let mut fake = box_sharing(true, true, true);
    let shared = install(&mut fake, &service(Some("shared"))).unwrap();
    let local = install(&mut fake, &service(Some("kindashared"))).unwrap();
    assert_eq!(shared.run_as, Some(RunAs::Shared));
    assert_eq!(local.run_as, Some(RunAs::Kindashared));
    assert_eq!(fake.store.installed.len(), 2);
}

#[test]
fn an_unknown_account_is_refused_as_a_bad_request() {
    for bad in [
        json!("root"),
        json!("nobody"),
        json!(1001),
        json!(["shared"]),
    ] {
        let mut doc = service(None);
        doc["runAs"] = bad;
        assert!(InstallRequest::parse(&doc).is_err(), "{doc}");
    }
}

#[test]
fn an_add_on_stays_with_the_owner() {
    let mut fake = box_sharing(true, true, true);
    let mut doc = json!({ "itemId": "skill:curated:architect", "target": "box" });
    let kept = install(&mut fake, &doc).unwrap();
    assert_eq!(kept.run_as, None);
    doc["runAs"] = json!("shared");
    let refused = install(&mut fake, &doc).unwrap_err();
    assert!(refused.downcast_ref::<Invalid>().is_some());
}

#[test]
fn the_open_accounts_follow_the_two_sides() {
    let settings = |storage, cluster, locally| {
        let fake = box_sharing(storage, cluster, locally);
        Overrides(&fake.config.join("\n")).settings()
    };
    assert_eq!(
        Accounts::of(&settings(false, false, false)).open(),
        [RunAs::Notshared]
    );
    assert_eq!(
        Accounts::of(&settings(true, false, true)).open(),
        [RunAs::Notshared, RunAs::Kindashared]
    );
    assert_eq!(
        Accounts::of(&settings(true, true, false)).open(),
        [RunAs::Notshared, RunAs::Shared]
    );
}

#[test]
fn the_service_list_names_the_open_accounts() {
    let mut fake = box_sharing(true, true, false);
    let list = store::ServiceList::of(&mut fake, store::Look::Now).unwrap();
    let doc = serde_json::to_value(&list).unwrap();
    assert_eq!(doc["runAs"], json!(["notshared", "shared"]));
    assert_eq!(doc["kind"], "service");
}
