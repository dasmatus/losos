use super::{Direction, Sides};

#[test]
fn a_store_alone_is_exported_and_the_rest_imported() {
    let mut sides = Sides::default();
    for name in ["b.speedrun", "a.git", "c.git", "c.speedrun", "README"] {
        sides.add(name);
    }
    assert_eq!(
        sides.plan(),
        [
            ("a.git".into(), Direction::Import),
            ("b.git".into(), Direction::Export),
            ("c.git".into(), Direction::Import),
        ]
    );
}
