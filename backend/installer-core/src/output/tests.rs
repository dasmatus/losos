use super::CurlConfig;

#[test]
fn curl_config_values_are_quoted() {
    assert_eq!(
        CurlConfig::quoted("a \"b\" \\ c\nd"),
        r#""a \"b\" \\ c\nd""#
    );
}
