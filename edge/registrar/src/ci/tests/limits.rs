use super::*;

#[tokio::test(start_paused = true)]
async fn limits_hold() {
    let (ci, _d) = queue().await;
    let mut bad = spec("x");
    bad.payload = serde_json::json!("steps");
    assert!(matches!(
        ci.submit("boxa", bad, vec![]).await,
        Err(CiError::Invalid(_))
    ));
    let mut bad = spec("x");
    bad.payload = serde_json::json!({ "run": "x".repeat(MAX_PAYLOAD_BYTES) });
    assert!(matches!(
        ci.submit("boxa", bad, vec![]).await,
        Err(CiError::Invalid(_))
    ));
    let mut bad = spec("x");
    bad.commit = "main".into();
    assert!(matches!(
        ci.submit("boxa", bad, vec![]).await,
        Err(CiError::Invalid(_))
    ));
    assert!(matches!(
        ci.submit("boxa", spec("x"), vec![0; MAX_ARCHIVE_BYTES + 1])
            .await,
        Err(CiError::Invalid(_))
    ));
    for i in 0..MAX_OPEN_PER_BOX {
        ci.submit("boxa", spec(&format!("j{i}")), vec![])
            .await
            .unwrap();
    }
    assert!(matches!(
        ci.submit("boxa", spec("y"), vec![]).await,
        Err(CiError::Full(_))
    ));
    // Another box is not held to boxa's count.
    ci.submit("boxb", spec("y"), vec![]).await.unwrap();
}

#[test]
fn the_log_is_capped() {
    let mut log = String::new();
    let mut cut = false;
    append(&mut log, &mut cut, &"é".repeat(MAX_LOG_BYTES));
    assert!(cut);
    assert!(log.len() < MAX_LOG_BYTES + 100);
    append(&mut log, &mut cut, "more");
    assert!(!log.ends_with("more"));
}
