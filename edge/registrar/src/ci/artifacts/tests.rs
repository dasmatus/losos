use super::super::{Ci, CiError, JobSpec, JobState, Report};
use std::time::Duration;

#[tokio::test]
async fn the_runner_puts_and_the_sender_takes_once() {
    let dir = std::env::temp_dir().join(format!("losos-ci-art-{}", std::process::id()));
    let ci = Ci::open(&dir).await.unwrap();
    let spec = JobSpec {
        name: "Build / nix".into(),
        payload: serde_json::json!({ "steps": [] }),
        timeout_secs: 600,
        repo: "matus/site".into(),
        commit: "a".repeat(40),
    };
    let id = ci.submit("boxa", spec, b"tar".to_vec()).await.unwrap();
    assert!(ci.put_artifact("boxb", &id, "site", b"x").await.is_err());
    let got = ci
        .claim("boxb", true, Duration::from_secs(1))
        .await
        .unwrap();
    assert_eq!(got.map(|c| c.id), Some(id.clone()));
    assert!(matches!(
        ci.put_artifact("boxc", &id, "site", b"x").await,
        Err(CiError::Forbidden)
    ));
    assert!(ci.put_artifact("boxb", &id, "../x", b"x").await.is_err());
    ci.put_artifact("boxb", &id, "site", b"bytes")
        .await
        .unwrap();
    assert!(ci
        .put_artifact("boxb", &id, "site", b"again")
        .await
        .is_err());
    assert!(
        ci.artifact_names("boxa", &id).await.is_err(),
        "not over yet"
    );
    let end = Report {
        state: Some(JobState::Success),
        ..Report::default()
    };
    ci.update("boxb", &id, end).await.unwrap();
    assert!(
        ci.artifact_names("boxb", &id).await.is_err(),
        "only the sender"
    );
    assert_eq!(ci.artifact_names("boxa", &id).await.unwrap(), ["site"]);
    assert_eq!(
        ci.take_artifact("boxa", &id, "site").await.unwrap(),
        b"bytes"
    );
    assert!(
        ci.take_artifact("boxa", &id, "site").await.is_err(),
        "taken once"
    );
    assert_eq!(
        ci.artifact_names("boxa", &id).await.unwrap(),
        [] as [std::string::String; 0]
    );
    let _ = std::fs::remove_dir_all(dir);
}
