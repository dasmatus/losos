use super::*;

#[test]
fn a_relation_reads_from_both_ends() {
    assert_eq!(Relation::stored("blocked_by", 1, 2), Ok((2, 1, "blocks")));
    assert_eq!(Relation::seen("blocks".into(), true), "blocked_by");
    assert_eq!(Relation::seen("blocks".into(), false), "blocks");
    assert_eq!(Relation::seen("relates".into(), true), "relates");
    assert_eq!(
        Relation::stored("likes", 1, 2).unwrap_err().to_string(),
        "likes is not a relation"
    );
}
