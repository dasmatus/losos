use super::*;

#[test]
fn a_list_is_never_longer_than_it_may_be() {
    assert_eq!(Lists::search(None), 200);
    assert_eq!(Lists::search(Some("0")), 1);
    assert_eq!(Lists::search(Some("900")), 200);
    assert_eq!(Lists::media(Some("x")), 500);
    assert_eq!(Lists::media(Some("0")), 0);
    assert_eq!(Lists::media(Some("9000")), 5000);
    assert_eq!(Media::prefixes(Some("odd")), ["image/", "video/"]);
}
