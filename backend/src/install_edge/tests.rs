use super::MediumEdge;

#[test]
fn the_credential_is_the_edge_or_nothing() {
    let dir = std::env::temp_dir().join(format!("losos-edge-url-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    assert_eq!(MediumEdge::credential_in(&dir), None);
    std::fs::write(dir.join("losos.edge-url"), "\n").unwrap();
    assert_eq!(MediumEdge::credential_in(&dir), None);
    std::fs::write(dir.join("losos.edge-url"), "https://edge.test\n").unwrap();
    assert_eq!(
        MediumEdge::credential_in(&dir).as_deref(),
        Some("https://edge.test")
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
