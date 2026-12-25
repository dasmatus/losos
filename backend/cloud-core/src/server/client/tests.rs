use super::*;

#[test]
fn a_person_sees_only_their_own_account() {
    let ask = |path: &str| ClientAsk::of("GET", path, "", "eva");
    assert_eq!(ask("/ocs/v2.php/cloud/user"), Some(ClientAsk::Account));
    assert_eq!(ask("/ocs/v1.php/cloud/users/eva"), Some(ClientAsk::Account));
    assert_eq!(
        ask("/ocs/v1.php/cloud/users/bob"),
        Some(ClientAsk::OtherAccount)
    );
    assert_eq!(ask("/ocs/v2.php/cloud/groups"), None);
    assert_eq!(
        ClientAsk::of("POST", "/ocs/v2.php/cloud/user", "", "eva"),
        None
    );
}

#[test]
fn a_thumbnail_is_as_large_as_its_longer_side() {
    let read = Thumbnail::read;
    let thumbnail = |file, size| Some(Thumbnail { file, size });
    assert_eq!(read("fileId=7&x=64&y=512"), thumbnail(7, 512));
    assert_eq!(read("fileId=7&x=64"), thumbnail(7, 256));
    assert_eq!(read("x=64&y=64"), None);
    assert_eq!(read("fileId=a"), None);
}
