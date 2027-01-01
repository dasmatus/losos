//! The steps for GitLab. Comments are asked for an issue at a time there,
//! so those without any are passed over.

use super::Work;
use crate::forge::db::Rows;
use crate::forge::importing::Stop;
use losos_forge_core::gitlab::{
    Approvals, Detail, Discussion, Issue, MergeRequest, Note, Numbered, Numbers, Page, Status,
};
use losos_forge_core::import::{Listed, Phase};

/// What is asked about once issues and merge requests are here.
#[derive(Default)]
struct Later {
    issues: Vec<i64>,
    merge_requests: Vec<i64>,
    /// The open ones: number, newest commit and last change.
    open: Vec<(i64, String, String)>,
}

impl Work<'_> {
    pub(super) fn gitlab(&self, rows: &mut Rows<'_>) -> Result<(), Stop> {
        self.begin(Phase::Issues)?;
        let (issue, request) = (Page::LastIssue, Page::LastMergeRequest);
        let numbers = Numbers::after(self.newest(issue)?, self.newest(request)?);
        let mut later = Later::default();
        self.pages(Page::Issues, |issues: Vec<Issue>| {
            // Repos has no issue that only some who see the code may read.
            let issues = issues.into_iter().filter(|one| !one.confidential());
            let issues: Vec<_> = issues.collect();
            let told = issues.iter().filter(|one| one.user_notes_count() > 0);
            later.issues.extend(told.map(Issue::iid));
            let entries: Vec<_> = issues.into_iter().map(Issue::entry).collect();
            Ok(rows.issues(&entries)?)
        })?;
        self.begin(Phase::Pulls)?;
        self.pages(Page::MergeRequests, |requests: Vec<MergeRequest>| {
            let mut pulls = Vec::new();
            for request in requests {
                if request.user_notes_count() > 0 {
                    later.merge_requests.push(request.iid());
                }
                if request.is_open() {
                    let (head, at) = (request.head().into(), request.updated_at().clone());
                    later.open.push((request.iid(), head, at));
                }
                let kept = format!("refs/merge-requests/{}/head", request.iid());
                let start = self.start(&request)?;
                pulls.push(self.based(request.pull(numbers, start), &kept)?);
            }
            self.still_wanted()?;
            Ok(rows.pulls(&pulls)?)
        })?;
        self.begin(Phase::Comments)?;
        self.talk(rows, numbers, &later)?;
        self.begin(Phase::Checks)?;
        for (_, head, _) in &later.open {
            self.jobs(head)?;
        }
        Ok(())
    }

    fn newest(&self, page: Page<'_>) -> Result<Option<i64>, Stop> {
        let listed: Option<Listed<Numbered>> = self.part(|forge| forge.list(&page))?;
        let newest = listed.and_then(|listed| listed.into_entries().pop());
        Ok(newest.map(|one| one.iid()))
    }

    /// The commit the changes start at, where git alone cannot tell.
    fn start(&self, request: &MergeRequest) -> Result<Option<String>, Stop> {
        if !request.left_no_commit() {
            return Ok(None);
        }
        let asked = Page::MergeRequest(request.iid());
        let detail: Option<Detail> = self.part(|forge| forge.one(&asked))?;
        Ok(detail.and_then(Detail::start))
    }

    /// GitLab shows comments to who is signed in, so without a token the
    /// first answer is the last one asked for.
    fn talk(&self, rows: &mut Rows<'_>, numbers: Numbers, later: &Later) -> Result<(), Stop> {
        for issue in &later.issues {
            let shown = self.pages(
                |page| Page::Notes(*issue, page),
                |notes: Vec<Note>| {
                    let notes = notes.into_iter().filter(Note::is_for_all);
                    let said: Vec<_> = notes.map(|note| note.said(*issue)).collect();
                    Ok(rows.comments(&said)?)
                },
            )?;
            if !shown && !self.forge.has_token() {
                return Ok(());
            }
        }
        for request in &later.merge_requests {
            let number = numbers.merge_request(*request);
            let shown = self.pages(
                |page| Page::Discussions(*request, page),
                |discussions: Vec<Discussion>| {
                    let (said, lines) = Discussion::split(discussions, number);
                    rows.comments(&said)?;
                    Ok(rows.lines(&lines)?)
                },
            )?;
            if !shown && !self.forge.has_token() {
                return Ok(());
            }
        }
        for (request, head, at) in &later.open {
            let asked = Page::Approvals(*request);
            let approvals: Option<Approvals> = self.part(|forge| forge.one(&asked))?;
            self.still_wanted()?;
            if let Some(approvals) = approvals {
                let number = numbers.merge_request(*request);
                rows.reviews(number, &approvals.reviews(head, at))?;
            }
        }
        Ok(())
    }

    /// What the jobs of a pipeline said about `commit`.
    fn jobs(&self, commit: &str) -> Result<(), Stop> {
        let mut found = Vec::new();
        self.pages(
            |page| Page::Statuses(commit, page),
            |jobs: Vec<Status>| {
                found.extend(jobs.iter().map(Status::kept));
                Ok(())
            },
        )?;
        self.keep_checks(commit, &found)
    }
}
