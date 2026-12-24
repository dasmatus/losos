use super::*;

fn with(value: &Value) -> Map<String, Value> {
    value.as_object().unwrap().clone()
}

#[test]
fn paths_stay_in_the_workspace() {
    let relative = |path| StepPath::relative(path, "/github/workspace");
    assert_eq!(relative(" /github/workspace/dist "), Some("dist"));
    assert_eq!(relative("./dist/*"), Some("./dist/*"));
    assert_eq!(relative("a..b"), Some("a..b"));
    for bad in ["/etc", "../etc", "a/../../etc", "/github/workspace/.."] {
        assert_eq!(relative(bad), None, "{bad}");
    }
}

#[test]
fn an_upload_has_a_name_and_a_word_for_finding_nothing() {
    let upload = Upload::of(&with(&json!({ "path": "dist" })));
    assert_eq!(upload.name, "artifact");
    assert_eq!(upload.missing, Missing::Warn);
    assert_eq!(
        upload.said(Some(3)).unwrap(),
        "Uploaded artifact (3 bytes gzipped); the run keeps it."
    );
    assert!(upload.said(None).unwrap().starts_with("##[warning]"));
    let quiet = Upload::of(&with(&json!({ "if-no-files-found": "ignore" })));
    assert_eq!(quiet.said(None), None);
    assert!(Upload::fits(Limit::Bytes.get()).is_ok());
    assert_eq!(
        Upload::fits(Limit::Bytes.get() + (1 << 20)).unwrap_err(),
        "the artifact is 25 MiB gzipped; one keeps at most 24 MiB"
    );
}

#[test]
fn a_download_takes_one_or_all() {
    let names = || vec!["site".to_string(), "app".to_string()];
    assert_eq!(Download::pick("", names()).unwrap(), ["app", "site"]);
    assert_eq!(Download::pick("site", names()).unwrap(), ["site"]);
    assert_eq!(
        Download::pick("other", names()).unwrap_err(),
        "the run has no artifact named other"
    );
    let all = Download::of(&Map::new());
    assert_eq!(all.outputs("/ws")["download-path"], "/ws");
}
