use super::*;

#[test]
fn a_blank_value_is_unset() {
    let runner = Runner::of(|name| match name {
        "LOSOS_TAG_MODEL" => Some("  ".into()),
        "LOSOS_TAG_MESH_URL" => Some("http://head".into()),
        _ => None,
    });
    assert_eq!(runner.model, None);
    assert_eq!(runner.mesh_url.as_deref(), Some("http://head"));
    assert_eq!(runner.mesh_model, None);
}
