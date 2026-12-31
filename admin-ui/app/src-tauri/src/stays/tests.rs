use super::Stays;

#[test]
fn it_stays_until_the_person_says_no() {
    let own = tempfile::tempdir().expect("a folder");
    let stays = Stays::within(&own.path().join("not there yet"));
    assert!(stays.on());
    stays.turn(false);
    assert!(!stays.on());
    stays.turn(true);
    assert!(stays.on());
}
