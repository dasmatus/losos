use super::*;

#[test]
fn round_trips_the_rfc_4648_vectors() {
    for (plain, coded) in [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
        ("fooba", "Zm9vYmE="),
        ("foobar", "Zm9vYmFy"),
    ] {
        assert_eq!(encode(plain.as_bytes()), coded);
        assert_eq!(decode(coded).unwrap(), plain.as_bytes());
    }
    assert_eq!(encode(&[0xff, 0xfe]), "//4=");
}

#[test]
fn refuses_what_is_not_base64() {
    for bad in ["Zg", "Zg=a", "Z===", "Zg==Zm8=", "Z!8=", "not base64"] {
        assert_eq!(decode(bad), None, "{bad}");
    }
}
