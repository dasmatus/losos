use super::super::testing::Bench;
use super::super::{CiError, MAX_JOBS, MAX_OPEN_PER_BOX};
use super::QueueLimit;
use losos_states::State;

#[tokio::test(start_paused = true)]
async fn a_box_that_cancels_its_jobs_makes_room_out_of_its_own() {
    let bench = Bench::open().await;
    let theirs = bench.submit("boxb").await.unwrap();
    bench.ci().cancel("boxb", &theirs).await.unwrap();
    let first = bench.submit("boxa").await.unwrap();
    bench.ci().cancel("boxa", &first).await.unwrap();
    let mut last = first.clone();
    for _ in 0..QueueLimit::KeptPerBox as usize {
        tokio::time::advance(std::time::Duration::from_millis(1)).await;
        last = bench.submit("boxa").await.unwrap();
        bench.ci().cancel("boxa", &last).await.unwrap();
    }
    let kept = bench.ci().jobs.lock().await.len();
    assert_eq!(kept, QueueLimit::KeptPerBox as usize + 1);
    assert_eq!(bench.view("boxa", &first).await.state, State::Lost);
    assert_eq!(bench.view("boxa", &last).await.state, State::Cancelled);
    assert_eq!(bench.view("boxb", &theirs).await.state, State::Cancelled);
}

#[tokio::test(start_paused = true)]
async fn a_full_queue_forgets_finished_jobs_and_never_open_ones() {
    let bench = Bench::open().await;
    let mut opened = 0;
    // Every place but one is an open job, 64 from each box.
    while opened < MAX_JOBS - 1 {
        let origin = format!("box{}", opened / MAX_OPEN_PER_BOX);
        bench.submit(&origin).await.unwrap();
        opened += 1;
    }
    let done = bench.submit("busy").await.unwrap();
    bench.ci().cancel("busy", &done).await.unwrap();
    bench.submit("late").await.unwrap();
    assert_eq!(bench.view("busy", &done).await.state, State::Lost);
    assert!(matches!(bench.submit("later").await, Err(CiError::Full(_))));
}
