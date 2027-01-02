//! The steps for GitHub, and for Forgejo and Gitea, which answer much the
//! same.

use super::Work;
use crate::forge::db::Rows;
use crate::forge::importing::Stop;
use losos_forge_core::github::{Check, CheckRuns, Entry, Marks, Page, Pull, Reviewed, Written};
use losos_forge_core::import::{Phase, Site};

impl Work<'_> {
    fn is_forgejo(&self) -> bool {
        self.forge.source().site() == Site::Forgejo
    }

    pub(super) fn github(&self, rows: &mut Rows<'_>) -> Result<(), Stop> {
        self.begin(Phase::Issues)?;
        self.pages(Page::Issues, |entries: Vec<Entry>| {
            let issues: Vec<_> = entries.into_iter().filter(|one| !one.is_pull()).collect();
            Ok(rows.issues(&issues)?)
        })?;
        self.begin(Phase::Pulls)?;
        // Reviews are listed for one pull request at a time, so only some
        // are asked about: the open ones, whose verdicts still count, and
        // on Forgejo those with comments on lines, which are in reviews.
        let (mut open, mut reviewed) = (Vec::new(), Vec::new());
        self.pages(Page::Pulls, |pulls: Vec<Pull>| {
            let based = pulls.into_iter().map(|pull| {
                let kept = format!("refs/pull/{}/head", pull.number());
                self.based(pull, &kept)
            });
            let pulls = based.collect::<anyhow::Result<Vec<_>>>()?;
            rows.pulls(&pulls)?;
            for (pull, _) in pulls {
                if pull.is_open() || pull.review_comments() > 0 {
                    reviewed.push(pull.number());
                }
                if pull.is_open() {
                    open.push(pull);
                }
            }
            Ok(())
        })?;
        self.begin(Phase::Comments)?;
        self.pages(Page::Comments, |said| Ok(rows.comments(&said)?))?;
        for number in reviewed {
            self.reviews(rows, number)?;
        }
        if !self.is_forgejo() {
            self.pages(Page::LineComments, |lines| Ok(rows.lines(&lines)?))?;
        }
        self.begin(Phase::Checks)?;
        for pull in &open {
            self.checks(pull.head())?;
        }
        Ok(())
    }

    fn reviews(&self, rows: &mut Rows<'_>, number: i64) -> Result<(), Stop> {
        let mut about_lines = Vec::new();
        self.pages(
            |page| Page::Reviews(number, page),
            |reviews: Vec<Reviewed>| {
                let with_lines = reviews.iter().filter(|one| one.comments_count() > 0);
                about_lines.extend(with_lines.map(Reviewed::id));
                Ok(rows.reviews(number, &reviews)?)
            },
        )?;
        let mut written: Vec<Written> = Vec::new();
        for review in about_lines {
            let asked = Page::Written(number, review);
            let more: Option<Vec<Written>> = self.part(|forge| forge.one(&asked))?;
            written.extend(more.into_iter().flatten());
        }
        self.still_wanted()?;
        Ok(rows.lines(&Written::lines(written))?)
    }

    fn checks(&self, commit: &str) -> Result<(), Stop> {
        let mut found = Vec::new();
        for page in 1.. {
            if self.is_forgejo() {
                break;
            }
            let asked = Page::CheckRuns(commit, page);
            let runs: CheckRuns = self.ask(|forge| forge.one(&asked))?;
            found.extend(runs.check_runs().iter().map(Check::status));
            if runs.check_runs().len() < Page::length() {
                break;
            }
        }
        let marks: Option<Marks> = self.part(|forge| forge.one(&Page::Statuses(commit)))?;
        let source = self.forge.source();
        found.extend(marks.iter().flat_map(|marks| marks.statuses(source)));
        self.keep_checks(commit, &found)
    }
}
