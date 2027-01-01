use losos::sync::{Stage, Status};

use super::{Choice, Report, Row};

struct Boxes;

impl Boxes {
    fn at(stages: &[Stage]) -> Report {
        let each = stages.iter().enumerate().map(|(index, stage)| {
            let status = Status::default().with_stage(*stage);
            (format!("https://box{index}.local"), status)
        });
        Report::from_all(each, true)
    }

    fn has(report: &Report, wanted: &Choice) -> bool {
        let rows = report.menu();
        rows.iter()
            .any(|row| matches!(row, Row::Press(choice, _) if choice == wanted))
    }
}

#[test]
fn what_needs_the_person_is_what_the_icon_shows() {
    use Stage::{Failed, Off, Paused, Synced, Syncing};
    let mood = |stages: &[Stage]| Boxes::at(stages).mood();
    assert_eq!(mood(&[Synced, Syncing, Failed]), Failed);
    assert_eq!(mood(&[Synced, Syncing, Paused]), Syncing);
    assert_eq!(mood(&[Synced, Paused]), Synced);
    assert_eq!(mood(&[Paused, Paused]), Paused);
    assert_eq!(mood(&[Off]), Syncing);
    assert_eq!(mood(&[]), Off);
}

#[test]
fn the_menu_pauses_or_goes_on_and_opens_each_folder() {
    let report = Boxes::at(&[Stage::Synced, Stage::Syncing]);
    assert!(Boxes::has(&report, &Choice::Pause));
    assert!(!Boxes::has(&report, &Choice::Resume));
    for url in ["https://box0.local", "https://box1.local"] {
        assert!(Boxes::has(&report, &Choice::Folder(url.into())));
    }
    let paused = Boxes::at(&[Stage::Paused]);
    assert!(Boxes::has(&paused, &Choice::Resume));
    assert!(!Boxes::has(&paused, &Choice::Pause));
}

#[test]
fn a_box_that_is_stuck_says_why_in_a_line_that_fits() {
    let status = Status::default()
        .with_stage(Stage::Failed)
        .with_detail(Some("ž".repeat(200)));
    let report = Report::from_all([("https://box.local/".into(), status)].into_iter(), false);
    let rows = report.menu();
    let Row::Says(state) = &rows[0] else {
        panic!("{rows:?}")
    };
    assert!(state.starts_with("box.local: "), "{state}");
    assert_eq!(rows[1], Row::Says(format!("{}…", "ž".repeat(80))));
    assert!(rows
        .iter()
        .any(|row| matches!(row, Row::Check(Choice::Stay, _, false))));
}

#[test]
fn with_nothing_synced_the_menu_opens_the_app_and_quits() {
    let rows = Boxes::at(&[]).menu();
    let [Row::Press(Choice::Open, _), Row::Line, Row::Press(Choice::Quit, quit)] = &rows[..] else {
        panic!("{rows:?}")
    };
    assert_eq!(quit, "Quit LosOS");
}
