//! An older signed copy sent again.

use super::{mesh_text, state};
use crate::fake::FakeLosos;

#[test]
fn an_older_signed_text_replayed_is_a_rollback() {
    let mut f = FakeLosos::new().with_mesh();
    let now = i64::try_from(f.clock()).unwrap();
    f.mesh_signed(&mesh_text("new"), now);
    assert_eq!(state(&mut f).0, "ok");
    f.state_mut().set_rebuild(None);
    // A paired box puts back last month's signed text.
    f.mesh_signed(&mesh_text("old"), now - 30 * 86_400);
    let (state, detail) = state(&mut f);
    assert_eq!(state, "refused", "{detail}");
    assert!(detail.contains("older"), "{detail}");
    assert_eq!(f.commits().len(), 2, "only the first take");
}
