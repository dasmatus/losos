//! A joined box leaves the managed options to its gateway.

use super::site::Doc;
use super::*;
use crate::edge::ManagedByEdge;
use crate::site::Scope;

/// A box joined to its company's gateway, with two options.
fn joined() -> FakeLosos {
    let option = |name: &str, managed: bool| {
        json!({ "name": name, "group": "x", "editor": { "kind": "bool" }, "nixType": "x",
            "default": false, "managed": managed })
    };
    let doc = Doc::declaring(vec![
        option("sharingMyStorage", true),
        option("chat.enable", true),
        option("tpm.tang.enable", false),
    ]);
    let mut fake = FakeLosos::new()
        .with_company_edge()
        .with_options_doc(Some(doc));
    EdgeLink::path(&mut fake, Some("http://edge.local:8443")).unwrap();
    fake
}

fn with_line(fake: &mut FakeLosos, line: &str) -> String {
    let now = fake.read_overrides().unwrap();
    let (body, _) = now.rsplit_once('}').unwrap();
    format!("{body}  {line}\n}}\n")
}

#[test]
fn a_managed_option_is_refused_on_the_box_and_taken_from_the_gateway() {
    let mut fake = joined();
    let body = with_line(&mut fake, "losos.chat.enable = true;");
    let refused = cmd_apply(&mut fake, &body).unwrap_err();
    let refused = refused.downcast_ref::<ManagedByEdge>().unwrap();
    assert_eq!(refused.setting(), "losos.chat.enable");
    assert_eq!(refused.gateway(), "http://edge.local:8443");
    assert!(cmd_change(&mut fake, Mode::Mesh)
        .unwrap_err()
        .is::<ManagedByEdge>());

    let change = [("chat.enable".to_string(), Some("true".to_string()))];
    cmd_site_set(&mut fake, &change, Scope::Gateway).unwrap();
    assert!(fake
        .read_overrides()
        .unwrap()
        .contains("chat.enable = true"));
}

#[test]
fn what_the_gateway_may_not_set_stays_with_the_box() {
    let mut fake = joined();
    let body = with_line(&mut fake, "losos.tpm.tang.enable = true;");
    cmd_apply(&mut fake, &body).unwrap();
}

#[test]
fn a_box_that_left_sets_everything_itself_again() {
    let mut fake = joined();
    EdgeLink::path(&mut fake, None).unwrap();
    let body = with_line(&mut fake, "losos.chat.enable = true;");
    cmd_apply(&mut fake, &body).unwrap();
}
