use std::vec::Vec;

use super::RunsAsked;

impl RunsAsked {
    fn of(limit: u32) -> RunsAsked {
        RunsAsked {
            limit: Some(limit),
            ..RunsAsked::default()
        }
    }

    /// Runs `newest` down to 1, of which the person sees each `seen`th, and
    /// how many reads that took.
    fn filled(&self, newest: i64, seen: i64) -> (Vec<i64>, usize) {
        let (mut page, mut reads) = (self.page(), 0);
        while let Some((before, limit)) = page.next_read() {
            reads += 1;
            let from = before.map_or(newest, |before| before - 1);
            let read: Vec<i64> = (1..=from).rev().take(limit as usize).collect();
            for run in read.iter().filter(|run| *run % seen == 0) {
                page.keep(*run);
            }
            page.after(read.last().copied());
        }
        (page.runs(), reads)
    }
}

#[test]
fn a_page_reads_on_past_runs_that_are_not_shown() {
    assert_eq!(RunsAsked::of(3).filled(9, 1), ([9, 8, 7].to_vec(), 1));
    assert_eq!(RunsAsked::of(3).filled(9, 3), ([9, 6, 3].to_vec(), 3));
}

#[test]
fn it_ends_where_the_runs_do() {
    assert_eq!(RunsAsked::of(5).filled(3, 1), ([3, 2, 1].to_vec(), 2));
    assert_eq!(RunsAsked::of(5).filled(0, 1), (Vec::new(), 1));
}

#[test]
fn it_gives_up_after_ten_reads() {
    assert_eq!(RunsAsked::of(1).filled(100, 1000), (Vec::new(), 10));
}

#[test]
fn a_page_holds_1_to_100_runs() {
    let size = |asked: &RunsAsked| asked.filled(500, 1).0.len();
    assert_eq!(size(&RunsAsked::default()), 30);
    assert_eq!(size(&RunsAsked::of(0)), 1);
    assert_eq!(size(&RunsAsked::of(4000)), 100);
}

#[test]
fn a_repository_is_asked_about_once() {
    let mut page = RunsAsked::default().page::<i64>();
    assert!(!page.may_read("eva", "site", || false));
    assert!(!page.may_read("eva", "site", || unreachable!()));
    assert!(page.may_read("eva", "blog", || true));
}

#[test]
fn half_a_name_is_no_repository() {
    let asked = |owner: &str, repo: &str| RunsAsked {
        owner: owner.into(),
        repo: repo.into(),
        ..RunsAsked::default()
    };
    assert_eq!(asked("eva", "site").repository(), Some(("eva", "site")));
    assert_eq!(asked("eva", "").repository(), None);
    assert_eq!(asked("", "site").repository(), None);
}
