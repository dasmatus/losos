use super::*;

#[test]
fn the_page_reads_these_shapes() {
    let said = |said: Said| serde_json::to_string(&said).unwrap();
    assert_eq!(said(Said::Live), r#"{"type":"live"}"#);
    let stopped = Said::Ended { error: None };
    assert_eq!(said(stopped), r#"{"type":"ended","error":null}"#);
    let failed = Said::Ended {
        error: Some("streamFailed"),
    };
    assert_eq!(said(failed), r#"{"type":"ended","error":"streamFailed"}"#);
}
