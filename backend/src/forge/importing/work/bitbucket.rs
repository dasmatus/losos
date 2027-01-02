//! The steps for Bitbucket, which has pull requests and no issues.

use super::Work;
use crate::forge::db::Rows;
use crate::forge::importing::Stop;
use losos_forge_core::bitbucket::{Comment, Ends, Page, Request};
use losos_forge_core::import::Phase;
use losos_forge_core::paths::CommitId;

impl Work<'_> {
    pub(super) fn bitbucket(&self, rows: &mut Rows<'_>) -> Result<(), Stop> {
        self.begin(Phase::Pulls)?;
        let mut told = Vec::new();
        let mut verdicts = Vec::new();
        self.pages(Page::Requests, |requests: Vec<Request>| {
            let mut pulls = Vec::new();
            for request in requests {
                let Some(ends) = self.ends(&request)? else {
                    continue;
                };
                let (number, head) = (request.id(), ends.head().clone());
                if request.comment_count() > 0 {
                    told.push((number, head.clone()));
                }
                if request.is_open() {
                    verdicts.push((number, request.reviews(&head)));
                }
                let base = ends.base().clone();
                pulls.push((request.pull(ends), base));
            }
            self.still_wanted()?;
            Ok(rows.pulls(&pulls)?)
        })?;
        self.begin(Phase::Comments)?;
        for (number, reviews) in verdicts {
            rows.reviews(number, &reviews)?;
        }
        for (number, head) in told {
            let mut all: Vec<Comment> = Vec::new();
            self.pages(
                |page| Page::Comments(number, page),
                |comments| {
                    all.extend::<Vec<Comment>>(comments);
                    Ok(())
                },
            )?;
            self.still_wanted()?;
            let (said, lines) = Comment::split(all, number, &head);
            rows.comments(&said)?;
            rows.lines(&lines)?;
        }
        Ok(())
    }

    /// The commits of a pull request as far as they are here. An open one
    /// without its commits has nothing to merge, so it stays away: `None`.
    fn ends(&self, request: &Request) -> anyhow::Result<Option<Ends>> {
        let (git, dir) = (self.state.git(), self.dir());
        let whole = |start: Option<&str>| match start {
            Some(start) if CommitId::is_start(start) => git.commit_starting(&dir, start),
            _ => Ok(None),
        };
        let [head, base, merge] = request.commits();
        let (head, base, merge) = (whole(head)?, whole(base)?, whole(merge)?);
        if request.is_open() {
            let here = !request.is_from_a_fork();
            let head = head.filter(|_| here);
            return Ok(head.map(|head| Ends::new(head, base.unwrap_or_default(), None)));
        }
        // What the merge stands on, then where the branch was to go.
        let before = match &merge {
            Some(merge) => git.parent_of(&dir, merge)?,
            None => None,
        };
        let head = head.or_else(|| merge.clone());
        let base = before.or(base).or_else(|| head.clone());
        let base = base.unwrap_or_default();
        let head = head.unwrap_or_else(|| base.clone());
        Ok(Some(Ends::new(head, base, merge)))
    }
}
