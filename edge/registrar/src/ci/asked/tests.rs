use super::super::testing::Bench;
use super::super::{Report, State, MAX_LOG_BYTES};

#[tokio::test(start_paused = true)]
async fn a_job_named_twice_is_answered_once() {
    let bench = Bench::open().await;
    let id = bench.submit("boxa").await.unwrap();
    let views = bench.ci().jobs("boxa", &vec![(id.clone(), 0); 256]).await;
    assert_eq!(views.len(), 1);
    assert_eq!(views[0].id, id);
}

#[tokio::test(start_paused = true)]
async fn long_logs_come_in_several_answers_and_whole() {
    let bench = Bench::open().await;
    let line = "é".repeat(MAX_LOG_BYTES / 2);
    let mut asked = Vec::new();
    for _ in 0..6 {
        let id = bench.submit("boxa").await.unwrap();
        bench.claim("boxb").await.unwrap();
        let end = Report {
            log: line.clone(),
            state: Some(State::Success),
            exit_code: Some(0),
            outputs: serde_json::json!({ "size": "12" }).as_object().cloned(),
        };
        bench.ci().update("boxb", &id, end).await.unwrap();
        asked.push((id, 0));
    }
    // As a box asks: each job until it reads that it is over, from the
    // length it was told last.
    let mut read = 0;
    let mut answers = 0;
    while !asked.is_empty() {
        let views = bench.ci().jobs("boxa", &asked).await;
        let carried: usize = views.iter().map(|view| view.log.len()).sum();
        assert!(carried <= 4 * MAX_LOG_BYTES);
        read += carried;
        for view in &views {
            assert_eq!(view.exit_code.is_some(), view.state == State::Success);
            assert_eq!(view.outputs.is_some(), view.state == State::Success);
        }
        asked = views
            .into_iter()
            .filter(|view| view.state != State::Success)
            .map(|view| (view.id, view.log_len))
            .collect();
        answers += 1;
    }
    assert_eq!(read, 6 * line.len());
    assert_eq!(answers, 2);
}

#[tokio::test(start_paused = true)]
async fn a_box_asks_one_question_at_a_time() {
    let bench = Bench::open().await;
    let asking = bench.ci().ask("boxa").unwrap();
    assert!(bench.ci().ask("boxa").is_none());
    assert!(bench.ci().ask("boxb").is_some());
    drop(asking);
    assert!(bench.ci().ask("boxa").is_some());
}
