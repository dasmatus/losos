use super::super::fixtures::Garden;
use super::*;

#[test]
fn an_area_needs_a_kind_and_a_visibility() {
    let good = Garden::area("git", "eva/wallet", Visibility::Internal);
    assert!(good.checked().is_ok());
    let bad = Area {
        kind: "photos".into(),
        ..good
    };
    assert!(bad.checked().is_err());
}

#[test]
fn an_unknown_visibility_is_rejected() {
    // The wire shape rejects anything but the three.
    for level in ["secret", "everyday"] {
        let area =
            format!(r#"{{"kind":"git","owner":"eva","ref":"eva/wallet","level":"{level}"}}"#);
        assert!(serde_json::from_str::<Area>(&area).is_err());
    }
}
