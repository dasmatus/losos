use super::*;

#[test]
fn chunks_join_in_number_order() {
    let mut names: Vec<String> = ["10", "2", "x", "1", "00000000000-5", "a"]
        .map(String::from)
        .to_vec();
    Chunks::order(&mut names);
    assert_eq!(names, ["00000000000-5", "1", "2", "10", "a", "x"]);
    assert!(!Chunks::is_chunk(".destination"));
}

#[test]
fn a_short_upload_is_said_in_bytes() {
    assert_eq!(Chunks::check(None, 3), Ok(()));
    assert_eq!(Chunks::check(Some(3), 3), Ok(()));
    assert_eq!(
        Chunks::check(Some(4), 3),
        Err("the chunks hold 3 bytes, not 4".into())
    );
}

#[test]
fn a_transfer_lists_its_chunks() {
    let out = Chunks::listing("/u/eva", "a b", &[("1".into(), 5)]);
    assert_eq!(*out[0].href(), "/u/eva/a%20b/");
    assert_eq!(*out[1].href(), "/u/eva/a%20b/1");
    assert_eq!(out[1].found()[1].1, "5");
}
