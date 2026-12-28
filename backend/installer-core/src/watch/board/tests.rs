use super::super::snapshot::WatchStep;
use super::{Board, Duration, InstallStatus, Measure, Step, StepStatus};
use crate::watch::measure::Unit;
use alloc::vec::Vec;
use alloc::{format, vec};

fn at(secs: u64) -> Duration {
    Duration::from_secs(secs)
}

fn planned() -> Board {
    let mut board = Board::new("box".into(), Vec::new());
    board.set_plan(
        &[Step::download(), Step::system()],
        vec!["/dev/sda".into()],
        true,
        at(2),
    );
    board
}

fn times(board: &Board, secs: u64) -> Vec<Option<u64>> {
    let steps = board.snapshot(at(secs)).into_steps();
    steps.iter().map(WatchStep::elapsed_secs).collect()
}

#[test]
fn a_step_is_timed_from_its_start_to_the_next_ones() {
    let mut board = planned();
    assert_eq!(times(&board, 5), [Some(3), None]);
    board.update_progress(1, None, None, at(10));
    assert_eq!(times(&board, 14), [Some(8), Some(4)]);
}

#[test]
fn the_end_stops_the_clock_and_says_how_it_went() {
    let mut board = planned();
    let mut failed = board.clone();
    board.mark_succeeded(true, at(20));
    let snapshot = board.snapshot(at(99));
    assert_eq!(snapshot.elapsed_secs(), 20);
    assert_eq!(*snapshot.status(), InstallStatus::Succeeded);
    assert!(snapshot
        .steps()
        .iter()
        .all(|step| *step.status() == StepStatus::Done));
    failed.mark_failed("no space".into(), at(7));
    let snapshot = failed.snapshot(at(99));
    assert_eq!(snapshot.error().as_deref(), Some("no space"));
    assert_eq!(snapshot.steps()[0].elapsed_secs(), Some(5));
    assert_eq!(*snapshot.steps()[1].status(), StepStatus::Pending);
}

#[test]
fn logs_are_numbered_and_capped_and_an_empty_line_is_none() {
    let mut board = planned();
    assert_eq!(board.push_log("\x1b[0m\r", at(3)), None);
    for line in 0..600 {
        assert!(board.push_log(&format!("line {line}"), at(3)).is_some());
    }
    let logs = board.snapshot(at(3)).into_logs();
    assert_eq!(logs.len(), 500);
    assert_eq!((logs[0].seq(), logs[499].seq()), (101, 600));
}

#[test]
fn a_step_keeps_its_largest_total_and_the_next_starts_afresh() {
    let of = |done, total| Measure::new(Unit::Bytes, done, total);
    let mut board = planned();
    assert!(board.set_measure(of(1, 5)));
    assert!(board.set_measure(of(2, 400)));
    assert!(!board.set_measure(of(2, 400)));
    assert!(!board.set_measure(of(3, 3)));
    assert_eq!(board.snapshot(at(3)).measure(), Some(of(2, 400)));
    board.update_progress(1, None, None, at(4));
    assert_eq!(board.snapshot(at(4)).measure(), None);
    assert!(
        !board.set_measure(of(400, 400)),
        "the last step's, read late"
    );
}
