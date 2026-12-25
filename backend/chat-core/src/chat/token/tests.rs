use super::*;

#[test]
fn tokens_are_read_from_the_header_or_the_old_query_parameter() {
    let one = |t: &str| Presented::One(t.to_string());
    assert_eq!(Presented::of(Some("Bearer abc"), "/x"), one("abc"));
    assert_eq!(
        Presented::of(
            None,
            "https://h/_matrix/media/v3/download/a/b?access_token=xyz&x=1"
        ),
        one("xyz")
    );
    assert_eq!(Presented::of(Some("Basic Zm9v"), "/x"), Presented::Nothing);
    assert_eq!(Presented::of(Some("Bearer a b"), "/x"), Presented::Nothing);
    assert_eq!(Presented::of(None, "/x"), Presented::Nothing);
}

#[test]
fn query_tokens_are_decoded_as_the_homeserver_decodes_them() {
    assert_eq!(
        Presented::of(None, "/x?access_token=%61pp1"),
        Presented::One("app1".to_string())
    );
    assert_eq!(
        Presented::of(None, "/x?access_token=a%2Bb+c"),
        Presented::One("a+b c".to_string())
    );
}

#[test]
fn two_tokens_in_one_request_are_ambiguous() {
    for (header, url) in [
        (None, "/x?access_token=a&access_token=b"),
        (Some("Bearer a"), "/x?access_token=b"),
        (Some("Bearer a"), "/x?access_token=a"),
    ] {
        assert_eq!(
            Presented::of(header, url),
            Presented::Ambiguous,
            "{header:?} {url}"
        );
        assert_eq!(Presented::of(header, url).token(), None);
    }
}
