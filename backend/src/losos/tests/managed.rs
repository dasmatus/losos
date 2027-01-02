//! The gateway a box is connected to manages it; one it only found does not.

use super::*;
use crate::edge::EdgeStatus;

/// The fake's edge.
fn url() -> String {
    "http://edge.local:8443".to_string()
}

#[test]
fn connecting_to_a_gateway_lets_it_manage_the_box() {
    let mut fake = FakeLosos::new().with_company_edge();
    let found = EdgeLink::document(&mut fake).unwrap();
    assert_eq!(found["manage"]["candidate"]["url"], url());
    assert_eq!(found["manage"]["managedBy"], Value::Null);
    assert_eq!(found["manage"]["active"], false);

    EdgeLink::path(&mut fake, Some(&url())).unwrap();
    let joined = EdgeLink::document(&mut fake).unwrap();
    assert_eq!(joined["manage"]["managedBy"], url());
    assert_eq!(joined["manage"]["active"], true);

    EdgeLink::path(&mut fake, None).unwrap();
    assert_eq!(*fake.state().managed_by(), None);
}

#[test]
fn a_box_configured_for_its_gateway_is_managed_after_a_scan() {
    let mut fake = FakeLosos::new().with_company_edge();
    let status = fake.edge_status().unwrap();
    Managed::join(&mut fake, &status, &[]).unwrap();
    assert_eq!(*fake.state().managed_by(), None);
    Managed::join(&mut fake, &status, &[url()]).unwrap();
    assert_eq!(*fake.state().managed_by(), Some(url()));

    // Out of reach, it stays joined and manages nothing meanwhile.
    Managed::join(&mut fake, &EdgeStatus::unknown(), &[url()]).unwrap();
    assert_eq!(*fake.state().managed_by(), Some(url()));
    let mut gone = fake.without_edge();
    assert_eq!(
        EdgeLink::document(&mut gone).unwrap()["manage"]["active"],
        false
    );
}

#[test]
fn a_box_with_no_owner_yet_joins_only_once_it_has_one() {
    let mut fake = FakeLosos::new().with_company_edge();
    fake.state_mut().set_claimed(false);
    let status = fake.edge_status().unwrap();
    Managed::join(&mut fake, &status, &[url()]).unwrap();
    assert_eq!(*fake.state().managed_by(), None);
    fake.state_mut().set_claimed(true);
    Managed::join(&mut fake, &status, &[url()]).unwrap();
    assert_eq!(*fake.state().managed_by(), Some(url()));
}

#[test]
fn an_official_edge_is_never_joined_even_when_picked() {
    // The fake's own edge is an official one.
    let mut fake = FakeLosos::new();
    EdgeLink::path(&mut fake, Some(&url())).unwrap();
    assert_eq!(*fake.state().managed_by(), None);
    let doc = EdgeLink::document(&mut fake).unwrap();
    assert_eq!(doc["manage"]["refused"], "officialEdge");

    // Nor does an older box's switch keep one.
    fake.state_mut().set_managed_by(Some(url()));
    assert_eq!(
        EdgeLink::document(&mut fake).unwrap()["manage"]["active"],
        false
    );
    let status = fake.edge_status().unwrap();
    Managed::join(&mut fake, &status, &[]).unwrap();
    assert_eq!(*fake.state().managed_by(), None);
    // A box whose own gateway is away, and uses an official edge meanwhile,
    // has not left it.
    let office = Some("http://office.local:8443".to_string());
    fake.state_mut().set_managed_by(office.clone());
    Managed::join(&mut fake, &status, &[]).unwrap();
    assert_eq!(*fake.state().managed_by(), office);
}

#[test]
fn a_box_is_joined_only_once_the_gateway_took_it() {
    let mut fake = FakeLosos::new().with_company_edge();
    for (said, word) in [
        (r#""taken":false,"status":null"#, "silent"),
        (r#""taken":false,"status":401"#, "refused"),
        (r#""taken":false,"status":409"#, "nameTaken"),
        (r#""taken":true,"manages":false"#, "managesNone"),
    ] {
        fake.set_edge_said(said);
        EdgeLink::path(&mut fake, Some(&url())).unwrap();
        assert_eq!(*fake.state().managed_by(), None, "{said}");
        let manage = EdgeLink::document(&mut fake).unwrap()["manage"].clone();
        assert_eq!(manage["joining"], json!({ "url": url(), "state": word }));
        assert_eq!(manage["managedBy"], Value::Null, "{said}");
    }

    // Its next answer is a yes.
    fake.set_edge_said(r#""taken":true,"manages":true"#);
    let status = fake.edge_status().unwrap();
    Managed::join(&mut fake, &status, &[url()]).unwrap();
    let manage = EdgeLink::document(&mut fake).unwrap()["manage"].clone();
    assert_eq!(manage["managedBy"], url());
    assert_eq!(manage["joining"], Value::Null);
}

#[test]
fn a_joined_box_stays_joined_while_its_gateway_is_silent() {
    let mut fake = FakeLosos::new().with_company_edge();
    EdgeLink::path(&mut fake, Some(&url())).unwrap();
    fake.set_edge_said(r#""taken":false,"status":null"#);
    let status = fake.edge_status().unwrap();
    Managed::join(&mut fake, &status, &[url()]).unwrap();
    assert_eq!(*fake.state().managed_by(), Some(url()));
}
