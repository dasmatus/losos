use super::*;

#[test]
fn a_path_comes_in_pieces() {
    assert_eq!(
        Path::segments("/cloud/api/files/by-id/7"),
        ["files", "by-id", "7"]
    );
    assert_eq!(Path::segments("/cloud/api/"), [] as [&str; 0]);
}

#[test]
fn the_first_value_counts_and_is_decoded() {
    let query = Query("path=a%20b+c&path=x&pack");
    assert_eq!(query.value("path").as_deref(), Some("a b c"));
    assert_eq!(query.value("pack").as_deref(), Some(""));
    assert_eq!(query.value("q"), None);
}
