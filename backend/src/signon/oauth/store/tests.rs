use super::*;

#[test]
fn a_token_from_before_levels_counts_as_one_factor() {
    let grants = Grants::memory().expect("store");
    grants
        .db
        .execute_batch(&[
            "ALTER TABLE tokens DROP COLUMN level",
            "INSERT INTO tokens VALUES ('d', 1, 'g', 'losos-tui', 'eva', '', 'box', 1, 2, 0)",
        ])
        .expect("an older store");
    for _ in 0..2 {
        grants.add_level("tokens").expect("added");
    }
    let level = grants
        .db
        .query_opt("SELECT level FROM tokens WHERE name = 'eva'", &[])
        .expect("read")
        .expect("kept")
        .int(0)
        .expect("a level");
    assert_eq!(level, 1);
}
