use super::Introspection;

#[test]
fn only_a_login_access_token_is_ever_asked_about() {
    assert!(Introspection::is_login_token(
        "authelia_at_VxmzpW5WKS3iq-QTcc7P2MK.RgODOyLEyqXPaAgfh-odoi2"
    ));
    assert!(Introspection::is_login_token(
        "losos_at_VxmzpW5WKS3iq-QTcc7P2MKRgODOyLEyqXPaAgfh-od"
    ));
    assert!(!Introspection::is_login_token("authelia_rt_abc.def"));
    assert!(!Introspection::is_login_token("losos_rt_abc"));
    assert!(!Introspection::is_login_token("losos_pat_0a1b2c3d_x"));
    assert!(!Introspection::is_login_token("authelia_at_a&token=b"));
    assert!(!Introspection::valid_host("box.local\r\nX-Evil: 1"));
    assert!(Introspection::valid_host("192.168.1.20"));
    assert!(Introspection::valid_host("mattbox.local:8443"));
}

#[test]
fn a_question_names_the_address_the_token_was_used_at() {
    let asked = Introspection::of("losos_at_abc", "mattbox.local").unwrap();
    let request = asked.request("s3cret");
    assert!(request.contains("X-Forwarded-Host: mattbox.local\r\n"));
    assert!(request.contains("Authorization: Basic bG9zb3NkOnMzY3JldA==\r\n"));
    assert!(request.contains("Content-Length: 47\r\n"));
    assert!(request.ends_with("\r\n\r\ntoken=losos_at_abc&token_type_hint=access_token"));
    assert!(Introspection::of("losos_at_abc", "").is_none());
    assert!(Introspection::of("losos_rt_abc", "mattbox.local").is_none());
}
