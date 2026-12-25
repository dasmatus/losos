use super::super::{Ci, CiError, JobSpec, Report, State};
use super::ArtifactLimit;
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
        state: Some(State::Success),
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

#[tokio::test]
async fn uploads_at_once_do_not_pass_the_limits_together() {
    let bench = super::super::testing::Bench::open().await;
    let id = bench.submit("boxa").await.unwrap();
    bench.claim("boxb").await.unwrap();
    let names: Vec<String> = (0..40).map(|number| format!("part{number}")).collect();
    let uploads = names
        .iter()
        .map(|name| bench.ci().put_artifact("boxb", &id, name, b"bytes"));
    let kept = futures_util::future::join_all(uploads)
        .await
        .into_iter()
        .flatten()
        .count();
    assert_eq!(kept, ArtifactLimit::PerJob.get());
    let same = (0..8).map(|_| bench.ci().put_artifact("boxb", &id, "part0", b"other"));
    assert!(futures_util::future::join_all(same)
        .await
        .iter()
        .all(Result::is_err));
}

#[tokio::test]
async fn uploads_at_once_do_not_overfill_the_edge() {
    let bench = super::super::testing::Bench::open().await;
    let id = bench.submit("boxa").await.unwrap();
    bench.claim("boxb").await.unwrap();
    // Another job's artifacts leave room for one more megabyte and a half.
    let held = bench.dir().join("artifacts/earlier");
    std::fs::create_dir_all(&held).unwrap();
    let room = (ArtifactLimit::TotalMib.get() as u64) << 20;
    let file = std::fs::File::create(held.join("big.tar.gz")).unwrap();
    file.set_len(room - (3 << 19)).unwrap();
    let data = vec![0; 1 << 20];
    let names = ["one", "two", "three", "four"];
    let uploads = names.map(|name| bench.ci().put_artifact("boxb", &id, name, &data));
    let kept = futures_util::future::join_all(uploads)
        .await
        .into_iter()
        .flatten()
        .count();
    assert_eq!(kept, 1);
}
