use super::CloneJob;
use alloc::string::String;
use alloc::vec::Vec;
use core::time::Duration;

fn argv(line: &str) -> Vec<String> {
    line.split(' ').map(String::from).collect()
}

#[test]
fn the_branch_is_optional() {
    let with = argv("git clone --branch channel/daily https://git.test/x /tmp/work");
    let mut job = CloneJob::parse(&with).unwrap();
    assert_eq!(
        job.args().join(" "),
        "clone --progress --depth 1 --branch channel/daily https://git.test/x /tmp/work"
    );
    job.branch = None;
    assert_eq!(
        job.args().join(" "),
        "clone --progress --depth 1 https://git.test/x /tmp/work"
    );
    let without = argv("git clone https://git.test/x /tmp/work");
    assert_eq!(CloneJob::parse(&without), Ok(job));
}

#[test]
fn a_clone_without_a_directory_is_refused() {
    assert_eq!(
        CloneJob::parse(&argv("git")).unwrap_err(),
        "the clone has no URL and directory: git"
    );
}

#[test]
fn it_tries_three_times_and_waits_longer_each_time() {
    let (line, pause) = CloneJob::retry(1, "reset by peer").unwrap();
    assert_eq!(
        line,
        "losos-install: clone attempt 1 of 3 failed, retrying: reset by peer"
    );
    assert_eq!(pause, Duration::from_secs(5));
    assert_eq!(
        CloneJob::retry(2, "").map(|(_, pause)| pause),
        Some(Duration::from_secs(10))
    );
    assert_eq!(CloneJob::retry(3, "reset by peer"), None);
}
