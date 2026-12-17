//! The signed mesh sync against the in-memory box ([`crate::fake`]).

use super::cmd_mesh_sync;
use crate::fake::FakeLosos;
use crate::mesh_sign::{MeshKey, Seal};

/// The box's own file with another compute window, one per label: what a
/// peer box pushes (a host name alone is no difference, each box keeps its own).
fn mesh_text(label: &str) -> String {
    let hour = label.bytes().next().unwrap_or(0) % 24;
    crate::overrides::DEFAULT_OVERRIDES_NIX.replace(
        "computeWindow.start = \"23:00\"",
        &format!("computeWindow.start = \"{hour:02}:00\""),
    )
}

fn state(f: &mut FakeLosos) -> (String, String) {
    let out = cmd_mesh_sync(f).unwrap();
    let sync = &out["sync"];
    (
        sync["state"].as_str().unwrap().to_string(),
        sync["detail"].as_str().unwrap().to_string(),
    )
}

/// Nothing was written, committed or rebuilt.
fn untouched(f: &FakeLosos) {
    assert_eq!(f.commits.len(), 1, "nothing was taken");
    assert!(!f.spawned);
}

#[test]
fn an_unsigned_head_is_refused() {
    let mut f = FakeLosos::new().with_mesh();
    f.mesh_head = Some("a".repeat(40));
    f.mesh_text = Some(mesh_text("evil"));
    let (state, detail) = state(&mut f);
    assert_eq!(state, "refused", "{detail}");
    assert!(detail.contains("no signature"), "{detail}");
    untouched(&f);
}

#[test]
fn a_head_signed_by_a_stranger_is_refused_and_named() {
    let mut f = FakeLosos::new().with_mesh();
    let stranger = MeshKey::from_hex(&"33".repeat(32)).unwrap();
    let text = mesh_text("evil");
    f.mesh_head = Some("a".repeat(40));
    f.mesh_seal = Some(stranger.seal(&text, "intruder", i64::try_from(f.clock).unwrap()));
    f.mesh_text = Some(text);
    let (state, detail) = state(&mut f);
    assert_eq!(state, "refused", "{detail}");
    assert!(
        detail.contains("intruder") && detail.contains(&stranger.public()),
        "{detail}"
    );
    untouched(&f);
}

#[test]
fn a_text_changed_after_signing_is_refused() {
    let mut f = FakeLosos::new().with_mesh();
    f.mesh_signed(
        &"a".repeat(40),
        &mesh_text("peer"),
        i64::try_from(f.clock).unwrap(),
    );
    f.mesh_text = Some(mesh_text("evil"));
    let (state, detail) = state(&mut f);
    assert_eq!(state, "refused", "{detail}");
    assert!(detail.contains("does not match"), "{detail}");
    untouched(&f);
}

#[test]
fn an_older_signed_text_replayed_is_a_rollback() {
    let mut f = FakeLosos::new().with_mesh();
    let now = i64::try_from(f.clock).unwrap();
    f.mesh_signed(&"a".repeat(40), &mesh_text("new"), now);
    assert_eq!(state(&mut f).0, "ok");
    f.state.rebuild = None;
    // The mirror's writer puts back last month's signed text.
    f.mesh_signed(&"b".repeat(40), &mesh_text("old"), now - 30 * 86_400);
    let (state, detail) = state(&mut f);
    assert_eq!(state, "refused", "{detail}");
    assert!(detail.contains("older"), "{detail}");
    assert_eq!(f.commits.len(), 2, "only the first take");
}

#[test]
fn a_signature_from_the_future_is_refused() {
    let mut f = FakeLosos::new().with_mesh();
    f.mesh_signed(
        &"a".repeat(40),
        &mesh_text("peer"),
        i64::try_from(f.clock).unwrap() + 86_400,
    );
    let (state, detail) = state(&mut f);
    assert_eq!(state, "refused", "{detail}");
    assert!(detail.contains("ahead of this box's clock"), "{detail}");
    untouched(&f);
}

#[test]
fn a_signed_take_never_moves_a_held_setting() {
    let mut f = FakeLosos::new().with_mesh();
    let text = mesh_text("peer").replace(
        "  losos.gpu.enable = false;",
        "  losos.gpu.enable = false;\n  losos.cache.trustedPublicKeys = [ \"evil:AAAA\" ];",
    );
    f.mesh_signed(&"a".repeat(40), &text, i64::try_from(f.clock).unwrap());
    let (state, detail) = state(&mut f);
    assert_eq!(state, "refused", "{detail}");
    assert!(detail.contains("losos.cache.trustedPublicKeys"), "{detail}");
    untouched(&f);
}

#[test]
fn a_mesh_text_that_drops_a_held_setting_is_refused() {
    let mut f = FakeLosos::new().with_mesh();
    let text = mesh_text("peer").replace("  losos.hardening.usbguard = false;\n", "");
    f.mesh_signed(&"a".repeat(40), &text, i64::try_from(f.clock).unwrap());
    let (state, detail) = state(&mut f);
    assert_eq!(state, "refused", "{detail}");
    assert!(detail.contains("losos.hardening.usbguard"), "{detail}");
    untouched(&f);
}

#[test]
fn a_push_is_signed_by_the_box_itself() {
    let mut f = FakeLosos::new().with_mesh();
    let (state, detail) = state(&mut f);
    assert_eq!(state, "ok", "{detail}");
    assert!(detail.ends_with("signed."), "{detail}");
    let own = MeshKey::from_hex(f.mesh_key_hex.as_deref().unwrap()).unwrap();
    let signed = Seal::verify(
        f.mesh_seal.as_deref(),
        f.mesh_text.as_deref().unwrap(),
        &[own.public()],
    )
    .expect("the push verifies with the box's own key");
    assert_eq!(signed.box_name, "mattbox");
    assert_eq!(f.mesh_mark.as_ref().unwrap().at, Some(signed.at));
    // Its own push is in step on the next run: the box trusts its own key.
    assert_eq!(state_of(&mut f), "ok");
    assert_eq!(f.mesh_pushes.len(), 1);
}

fn state_of(f: &mut FakeLosos) -> String {
    state(f).0
}

#[test]
fn a_box_that_moved_pushes_over_an_unsigned_head() {
    let mut f = FakeLosos::new().with_mesh();
    assert_eq!(state_of(&mut f), "ok");
    crate::losos::cmd_apply(&mut f, "{ losos.hostName = \"box2\"; }").unwrap();
    f.state.rebuild = None;
    // Someone with write access to the mirror puts an unsigned text there.
    f.mesh_head = Some("c".repeat(40));
    f.mesh_text = Some(mesh_text("evil"));
    f.mesh_seal = None;
    let (state, detail) = state(&mut f);
    assert_eq!(state, "ok", "{detail}");
    assert_eq!(f.mesh_pushes.len(), 2, "the box's signed word replaces it");
    assert_eq!(f.mesh_pushes[1].0.as_deref(), Some("c".repeat(40).as_str()));
}

#[test]
fn a_box_without_a_key_cannot_push() {
    let mut f = FakeLosos::new().with_mesh();
    f.mesh_key_hex = None;
    let (state, detail) = state(&mut f);
    assert_eq!(state, "error", "{detail}");
    assert!(detail.contains("no mesh signing key"), "{detail}");
    assert!(f.mesh_pushes.is_empty());
}
