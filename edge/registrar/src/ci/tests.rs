use super::*;

mod limits;

fn spec(name: &str) -> JobSpec {
    JobSpec {
        name: name.into(),
        payload: serde_json::json!({ "steps": [{ "run": "make test" }] }),
        timeout_secs: 600,
        repo: "matus/site".into(),
        commit: "a".repeat(40),
    }
}

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

async fn queue() -> (Ci, Dir) {
    let dir = std::env::temp_dir().join(format!(
        "losos-ci-{}-{}",
        std::process::id(),
        crate::identity::random_hex(8).unwrap()
    ));
    (Ci::open(&dir).await.unwrap(), Dir(dir))
}

#[tokio::test(start_paused = true)]
async fn another_box_gets_the_job_first() {
    let (ci, _d) = queue().await;
    let id = ci
        .submit("boxa", spec("build"), b"tar".to_vec())
        .await
        .unwrap();
    // The box that sent it waits out the grace.
    assert!(ci
        .claim("boxa", true, Duration::ZERO)
        .await
        .unwrap()
        .is_none());
    // A box that lends takes it at once, with the archive.
    let got = ci
        .claim("boxb", true, Duration::ZERO)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(got.id, id);
    assert_eq!(got.origin, "boxa");
    assert_eq!(got.archive, b"tar");
    // A box that does not lend now never sees it.
    let id2 = ci
        .submit("boxa", spec("test"), b"t".to_vec())
        .await
        .unwrap();
    assert!(ci
        .claim("boxc", false, Duration::ZERO)
        .await
        .unwrap()
        .is_none());
    // After the grace the sender's own runner may take it.
    tokio::time::advance(ORIGIN_GRACE).await;
    let own = ci
        .claim("boxa", false, Duration::ZERO)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(own.id, id2);
}

#[tokio::test(start_paused = true)]
async fn a_waiting_box_is_woken_by_a_new_job() {
    let (ci, _d) = queue().await;
    let ci = std::sync::Arc::new(ci);
    let waiter = {
        let ci = ci.clone();
        tokio::spawn(async move { ci.claim("boxb", true, Duration::from_secs(20)).await })
    };
    tokio::task::yield_now().await;
    let id = ci.submit("boxa", spec("build"), vec![1]).await.unwrap();
    let got = waiter.await.unwrap().unwrap().unwrap();
    assert_eq!(got.id, id);
}

#[tokio::test(start_paused = true)]
async fn the_log_and_the_end_reach_the_sender() {
    let (ci, _d) = queue().await;
    let id = ci.submit("boxa", spec("build"), vec![1]).await.unwrap();
    ci.claim("boxb", true, Duration::ZERO)
        .await
        .unwrap()
        .unwrap();
    let report = |log: &str, state: Option<State>| Report {
        log: log.into(),
        state,
        exit_code: state.map(|_| 0),
        outputs: state.map(|_| {
            serde_json::json!({ "size": "12" })
                .as_object()
                .unwrap()
                .clone()
        }),
    };
    assert!(!ci.update("boxb", &id, report("one\n", None)).await.unwrap());
    // Another box cannot report on it: it is told to stop.
    assert!(ci.update("boxc", &id, report("x", None)).await.unwrap());
    let v = ci.jobs("boxa", &[(id.clone(), 0)]).await;
    assert_eq!(v[0].state, State::Running);
    assert_eq!(v[0].runner.as_deref(), Some("boxb"));
    assert_eq!(v[0].log, "one\n");
    ci.update("boxb", &id, report("two\n", Some(State::Success)))
        .await
        .unwrap();
    let v = ci.jobs("boxa", &[(id.clone(), 4)]).await;
    assert_eq!(v[0].state, State::Success);
    assert_eq!(v[0].log, "two\n");
    assert_eq!(v[0].log_len, 8);
    assert_eq!(v[0].exit_code, Some(0));
    assert_eq!(v[0].outputs.as_ref().unwrap()["size"], "12");
    // Only the sender sees it.
    assert_eq!(
        ci.jobs("boxc", &[(id.clone(), 0)]).await[0].state,
        State::Lost
    );
}

#[tokio::test(start_paused = true)]
async fn a_quiet_box_loses_the_job_to_another() {
    let (ci, _d) = queue().await;
    let id = ci.submit("boxa", spec("build"), vec![1]).await.unwrap();
    ci.claim("boxb", true, Duration::ZERO)
        .await
        .unwrap()
        .unwrap();
    tokio::time::advance(LEASE + Duration::from_secs(1)).await;
    let again = ci
        .claim("boxc", true, Duration::ZERO)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(again.id, id);
    // The first box's late word stops it.
    assert!(ci.update("boxb", &id, Report::default()).await.unwrap());
    tokio::time::advance(LEASE + Duration::from_secs(1)).await;
    // Two boxes went quiet: it fails.
    assert!(ci
        .claim("boxd", true, Duration::ZERO)
        .await
        .unwrap()
        .is_none());
    let v = ci.jobs("boxa", &[(id, 0)]).await;
    assert_eq!(v[0].state, State::Error);
    assert!(v[0].log.contains("no box finished the job"));
}

#[tokio::test(start_paused = true)]
async fn cancel_stops_queued_and_running_jobs() {
    let (ci, _d) = queue().await;
    let queued = ci.submit("boxa", spec("a"), vec![1]).await.unwrap();
    ci.cancel("boxa", &queued).await.unwrap();
    assert!(ci
        .claim("boxb", true, Duration::ZERO)
        .await
        .unwrap()
        .is_none());
    let running = ci.submit("boxa", spec("b"), vec![1]).await.unwrap();
    ci.claim("boxb", true, Duration::ZERO)
        .await
        .unwrap()
        .unwrap();
    assert!(matches!(
        ci.cancel("boxc", &running).await,
        Err(CiError::NotFound)
    ));
    ci.cancel("boxa", &running).await.unwrap();
    assert!(ci
        .update("boxb", &running, Report::default())
        .await
        .unwrap());
}
