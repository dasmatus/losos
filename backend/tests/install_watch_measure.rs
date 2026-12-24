//! The install watcher's measured progress: git's and nix's own numbers, and
//! which step they belong to.

use losos_ctl::install_screen::Step;
use losos_ctl::install_watch::log_tail::LogTailer;
use losos_ctl::install_watch::measure::{Measure, Unit};
use losos_ctl::install_watch::state::WatchState;
use std::io::Write;
use std::sync::Arc;
use std::time::{Duration, Instant};

struct Lines;

impl Lines {
    /// What nix 2.34 draws on a terminal while it copies.
    fn nix(done: &str, total: &str) -> String {
        format!(
            "[\x1b[34;1m2\x1b[0m/\x1b[32;1m7\x1b[0m/63 copied (\x1b[32;1m{done}\x1b[0m/{total}), \x1b[32;1m4.5\x1b[0m/53.8 MiB DL] fetching \x1b[1mglibc\x1b[0m\x1b[K"
        )
    }

    fn mib(done: u64, total: u64) -> Measure {
        Measure {
            unit: Unit::Bytes,
            done: done << 20,
            total: total << 20,
        }
    }
}

fn fixture() -> Arc<WatchState> {
    let state = Arc::new(WatchState::new("box".to_owned(), Vec::new()));
    let step = |todo, doing| Step { todo, doing };
    state.set_plan(
        &[
            step("Download", "Downloading"),
            step("Install", "Installing"),
        ],
        vec!["/dev/sda".to_owned()],
        true,
    );
    state
}

#[test]
fn nix_copies_are_read_in_bytes() {
    assert_eq!(
        Measure::parse(&Lines::nix("45.0", "418.0 MiB")),
        Some(Lines::mib(45, 418))
    );
    assert_eq!(
        Measure::parse(&Lines::nix("512.0 MiB", "3.0 GiB")),
        Some(Lines::mib(512, 3072))
    );
    let start = Measure::parse(&Lines::nix("0.0 KiB", "164.0 MiB"));
    assert_eq!(start, Some(Lines::mib(0, 164)));
    let end = "[\x1b[34;1m1\x1b[0m/\x1b[32;1m62\x1b[0m/63 copied (\x1b[32;1m418.0\x1b[0m MiB)]";
    assert_eq!(Measure::parse(end), Some(Lines::mib(418, 418)));
}

#[test]
fn a_clone_is_read_in_objects() {
    let line = "Receiving objects:  45% (120/266), 1.20 MiB | 2.00 MiB/s";
    let measure = Measure {
        unit: Unit::Objects,
        done: 120,
        total: 266,
    };
    assert_eq!(Measure::parse(line), Some(measure));
    let redrawn = format!("Receiving objects:   1% (3/266)\r{line}\rReceiving objects:  46% (12");
    assert_eq!(Measure::last_in(&redrawn), Some(measure));
}

#[test]
fn other_output_is_no_measure() {
    for line in [
        "",
        "[1/2 built] building x",
        "Resolving deltas:  45% (1/2)",
        "copied (1/2)",
        "[1 copied (x/y MiB)]",
        "[1 copied (1.0/2.0 parsecs)]",
        "[1 copied (0.0 KiB)]",
    ] {
        assert_eq!(Measure::parse(line), None, "{line}");
    }
}

#[test]
fn a_step_keeps_its_largest_total_and_the_next_starts_afresh() {
    let state = fixture();
    state.set_measure(Lines::mib(1, 5));
    state.set_measure(Lines::mib(2, 400));
    state.set_measure(Lines::mib(3, 3));
    assert_eq!(state.snapshot().measure, Some(Lines::mib(2, 400)));

    state.update_progress(1, None, None);
    assert_eq!(state.snapshot().measure, None);
    state.set_measure(Lines::mib(400, 400));
    assert_eq!(state.snapshot().measure, None, "the last step's, read late");
}

#[test]
fn only_steps_that_started_have_a_time() {
    let state = fixture();
    let times = |state: &WatchState| {
        let steps = state.snapshot().steps;
        steps
            .iter()
            .map(|step| step.elapsed_secs)
            .collect::<Vec<_>>()
    };
    assert_eq!(times(&state), [Some(0), None]);
    state.update_progress(1, None, None);
    assert_eq!(times(&state), [Some(0), Some(0)]);
}

#[test]
fn the_log_keeps_lines_and_the_redraws_become_the_measure() {
    let dir = assert_fs::TempDir::new().unwrap();
    let path = dir.path().join("log");
    let state = fixture();
    let _tailer = LogTailer::start(path.clone(), Arc::clone(&state));
    let mut file = std::fs::File::create(&path).unwrap();
    let (first, second) = (
        Lines::nix("1.0", "418.0 MiB"),
        Lines::nix("45.0", "418.0 MiB"),
    );
    write!(
        file,
        "Script started on now\nplain\r\n\r{first}\r\x1b[Kwarning: kept\x1b[0m\r\n\r{second}"
    )
    .unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while state.snapshot().logs.len() < 2 && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    let snapshot = state.snapshot();
    let lines: Vec<_> = snapshot
        .logs
        .iter()
        .map(|entry| entry.line.as_str())
        .collect();
    assert_eq!(lines, ["plain", "warning: kept"]);
    assert_eq!(snapshot.measure, Some(Lines::mib(45, 418)));
}
