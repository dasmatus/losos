//! The signed mesh sync against the in-memory box ([`crate::fake`]).

use super::cmd_mesh_sync;
use crate::fake::FakeLosos;
use crate::mesh_folder::MeshCopy;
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

/// A copy of `box_name` with `text` and `seal` as they are.
fn copy(box_name: &str, text: &str, seal: Option<String>) -> MeshCopy {
    MeshCopy {
        box_name: box_name.to_string(),
        text: text.to_string(),
        seal,
    }
}

/// The box's first run writes its own copy; the second looks again.
fn second_run(f: &mut FakeLosos) -> (String, String) {
    assert_eq!(state(f).0, "ok");
    state(f)
}

/// Nothing was written, committed or rebuilt.
fn untouched(f: &FakeLosos) {
    assert_eq!(f.commits.len(), 1, "nothing was taken");
    assert!(!f.spawned);
}

#[test]
fn an_unsigned_copy_is_refused() {
    let mut f = FakeLosos::new().with_mesh();
    f.mesh_put(copy("evil", &mesh_text("evil"), None));
    let (state, detail) = second_run(&mut f);
    assert_eq!(state, "refused", "{detail}");
    assert!(detail.contains("no signature"), "{detail}");
    untouched(&f);
}

#[test]
fn a_copy_signed_by_a_stranger_is_refused_and_named() {
    let mut f = FakeLosos::new().with_mesh();
    let stranger = MeshKey::from_hex(&"33".repeat(32)).unwrap();
    let text = mesh_text("evil");
    let seal = stranger.seal(&text, "intruder", i64::try_from(f.clock).unwrap() + 60);
    f.mesh_put(copy("intruder", &text, Some(seal)));
    let (state, detail) = second_run(&mut f);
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
    f.mesh_signed(&mesh_text("peer"), i64::try_from(f.clock).unwrap());
    f.mesh_copies[0].text = mesh_text("evil");
    let (state, detail) = second_run(&mut f);
    assert_eq!(state, "refused", "{detail}");
    assert!(detail.contains("does not match"), "{detail}");
    untouched(&f);
}

#[test]
fn an_older_signed_text_replayed_is_a_rollback() {
    let mut f = FakeLosos::new().with_mesh();
    let now = i64::try_from(f.clock).unwrap();
    f.mesh_signed(&mesh_text("new"), now);
    assert_eq!(state(&mut f).0, "ok");
    f.state.rebuild = None;
    // A paired box puts back last month's signed text.
    f.mesh_signed(&mesh_text("old"), now - 30 * 86_400);
    let (state, detail) = state(&mut f);
    assert_eq!(state, "refused", "{detail}");
    assert!(detail.contains("older"), "{detail}");
    assert_eq!(f.commits.len(), 2, "only the first take");
}

#[test]
fn a_signature_from_the_future_is_refused() {
    let mut f = FakeLosos::new().with_mesh();
    f.mesh_signed(&mesh_text("peer"), i64::try_from(f.clock).unwrap() + 86_400);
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
    f.mesh_signed(&text, i64::try_from(f.clock).unwrap());
    let (state, detail) = state(&mut f);
    assert_eq!(state, "refused", "{detail}");
    assert!(detail.contains("losos.cache.trustedPublicKeys"), "{detail}");
    untouched(&f);
}

#[test]
fn a_mesh_text_that_drops_a_held_setting_is_refused() {
    let mut f = FakeLosos::new().with_mesh();
    let text = mesh_text("peer").replace("  losos.hardening.usbguard = false;\n", "");
    f.mesh_signed(&text, i64::try_from(f.clock).unwrap());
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
    let written = &f.mesh_published[0];
    let signed = Seal::verify(written.seal.as_deref(), &written.text, &[own.public()])
        .expect("the push verifies with the box's own key");
    assert_eq!(signed.box_name, "mattbox");
    assert_eq!(f.mesh_mark.as_ref().unwrap().at, Some(signed.at));
    // Its own push is in step on the next run: the box trusts its own key.
    assert_eq!(state_of(&mut f), "ok");
    assert_eq!(f.mesh_published.len(), 1);
}

fn state_of(f: &mut FakeLosos) -> String {
    state(f).0
}

#[test]
fn an_unsigned_copy_never_stops_the_box_from_writing_its_own() {
    let mut f = FakeLosos::new().with_mesh();
    assert_eq!(state_of(&mut f), "ok");
    crate::losos::cmd_apply(&mut f, "{ losos.hostName = \"box2\"; }").unwrap();
    f.state.rebuild = None;
    // A paired box puts an unsigned text in the folder.
    f.mesh_put(copy("evil", &mesh_text("evil"), None));
    let (state, detail) = state(&mut f);
    assert_eq!(state, "ok", "{detail}");
    assert_eq!(f.mesh_published.len(), 2, "the box writes its signed word");
}

#[test]
fn a_refused_copy_never_hides_a_newer_signed_one() {
    let mut f = FakeLosos::new().with_mesh();
    f.mesh_put(copy("evil", &mesh_text("evil"), None));
    f.mesh_signed(&mesh_text("peer"), i64::try_from(f.clock).unwrap());
    let (state, detail) = state(&mut f);
    assert_eq!(state, "ok", "{detail}");
    assert!(detail.contains("signed by peer"), "{detail}");
    assert_eq!(f.commits.len(), 2, "the signed copy was taken");
}

#[test]
fn a_hivemind_that_does_not_answer_is_a_report() {
    let mut f = FakeLosos::new().with_mesh();
    f.set_quirk(crate::fake::Quirk::MeshDown, true);
    assert_eq!(state_of(&mut f), "unavailable");
    assert_eq!(f.mesh_published, [] as [crate::mesh_folder::MeshCopy; 0]);
}

#[test]
fn a_box_without_a_key_cannot_push() {
    let mut f = FakeLosos::new().with_mesh();
    f.mesh_key_hex = None;
    let (state, detail) = state(&mut f);
    assert_eq!(state, "error", "{detail}");
    assert!(detail.contains("no mesh signing key"), "{detail}");
    assert_eq!(f.mesh_published, [] as [crate::mesh_folder::MeshCopy; 0]);
}
