use std::time::Duration;

use super::super::testing::Bench;
use super::super::{CiError, Report, State, LEASE};

#[tokio::test(start_paused = true)]
async fn reports_do_not_keep_a_job_past_its_time() {
    let bench = Bench::open().await;
    let id = bench.submit("boxa").await.unwrap();
    bench.claim("boxb").await.unwrap();
    let mut told_to_stop = 0;
    // Ten minutes of its own and twenty around them, reported every minute.
    for minute in 1..=31 {
        tokio::time::advance(Duration::from_mins(1)).await;
        let stop = bench.ci().update("boxb", &id, Report::default()).await;
        if stop.unwrap() {
            told_to_stop = minute;
            break;
        }
    }
    assert_eq!(told_to_stop, 31);
    let view = bench.view("boxa", &id).await;
    assert_eq!(view.state, State::Error);
    assert!(view.log.contains("ran past its timeout"), "{}", view.log);
    assert!(!bench.dir().join(format!("{id}.tar.gz")).exists());
    assert!(bench.claim("boxc").await.is_none());
}

#[tokio::test(start_paused = true)]
async fn a_box_that_ignores_a_cancel_loses_the_job() {
    let bench = Bench::open().await;
    let id = bench.submit("boxa").await.unwrap();
    bench.claim("boxb").await.unwrap();
    bench.ci().cancel("boxa", &id).await.unwrap();
    for _ in 0..3 {
        tokio::time::advance(Duration::from_secs(50)).await;
        // Asking again does not give the box more time.
        bench.ci().cancel("boxa", &id).await.unwrap();
        assert!(bench
            .ci()
            .update("boxb", &id, Report::default())
            .await
            .unwrap());
    }
    assert_eq!(bench.view("boxa", &id).await.state, State::Cancelled);
}

#[tokio::test(start_paused = true)]
async fn a_box_that_stops_in_time_still_says_how_the_job_ended() {
    let bench = Bench::open().await;
    let id = bench.submit("boxa").await.unwrap();
    bench.claim("boxb").await.unwrap();
    bench.ci().cancel("boxa", &id).await.unwrap();
    tokio::time::advance(Duration::from_mins(1)).await;
    let end = Report {
        log: "stopped\n".into(),
        state: Some(State::Cancelled),
        ..Report::default()
    };
    bench.ci().update("boxb", &id, end).await.unwrap();
    let view = bench.view("boxa", &id).await;
    assert_eq!(
        (view.state.as_str(), view.log.as_str()),
        ("cancelled", "stopped\n")
    );
}

#[tokio::test(start_paused = true)]
async fn a_cancelled_job_is_not_handed_out_again_when_its_box_goes_quiet() {
    let bench = Bench::open().await;
    let id = bench.submit("boxa").await.unwrap();
    bench.claim("boxb").await.unwrap();
    bench.ci().cancel("boxa", &id).await.unwrap();
    tokio::time::advance(LEASE + Duration::from_secs(1)).await;
    assert!(bench.claim("boxc").await.is_none());
    let view = bench.view("boxa", &id).await;
    assert_eq!(view.state, State::Cancelled);
    assert!(view.finished_at.is_some());
    assert!(!bench.dir().join(format!("{id}.tar.gz")).exists());
}

#[tokio::test(start_paused = true)]
async fn a_refused_report_does_not_renew_the_lease() {
    let bench = Bench::open().await;
    let id = bench.submit("boxa").await.unwrap();
    bench.claim("boxb").await.unwrap();
    tokio::time::advance(LEASE).await;
    let wrong = Report {
        state: Some(State::Running),
        ..Report::default()
    };
    assert!(matches!(
        bench.ci().update("boxb", &id, wrong).await,
        Err(CiError::Invalid(_))
    ));
    tokio::time::advance(Duration::from_secs(1)).await;
    assert_eq!(bench.claim("boxc").await.unwrap().id, id);
}
