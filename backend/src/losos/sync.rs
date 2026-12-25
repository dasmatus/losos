//! One sync of `/etc/nixos` with LosOS Repos, in three steps so the long one
//! needs no lock: [`Sync::decide`] and [`Sync::finish`] are commands like
//! any other, and [`Sync::push`] between them only sends a commit that is
//! already decided on. `IoLosos::sync_config` runs the three.

use super::{cmd_config, ensure_owner, ensure_repo, heal, pull, Losos};
use crate::config_repo::{NotUp, RepoConfig, Stamped, SyncPlan, SyncReport};
use losos_states::State;
use serde_json::Value;

/// What a sync has to do, or how it went.
///
/// Every way it can fail is a *report*, not an error: LosOS Repos not up yet
/// is the normal state of a box in its first minutes, and the owner reads
/// the outcome on the History pane either way.
pub(crate) struct Sync {
    /// What the last report said, so a failure tried again is logged once.
    last: Option<String>,
    step: Step,
}

enum Step {
    /// The box is behind on LosOS Repos by this commit.
    Push(Push),
    Settled(SyncReport),
}

struct Push {
    url: String,
    branch: String,
    sha: String,
}

impl Push {
    /// The commit is named rather than `HEAD`: the box may commit an Apply
    /// while this runs, and the next sync sends that one.
    fn send<L: Losos>(&self, appliance: &mut L) -> anyhow::Result<SyncReport> {
        appliance.config_push(&self.url, &self.branch, &self.sha)?;
        let short: String = self.sha.chars().take(10).collect();
        let mut report = Stamped::report(State::Ok, format!("Pushed {short} to LosOS Repos."));
        report.set_remote_head(Some(self.sha.clone()));
        Ok(report)
    }
}

impl Sync {
    /// Work out what the sync has to do, and do all of it but a push.
    pub(crate) fn decide<L: Losos>(
        appliance: &mut L,
        repo: Option<&RepoConfig>,
    ) -> anyhow::Result<Self> {
        let last = appliance.load_sync_report()?.map(SyncReport::into_detail);
        let step = match repo {
            Some(repo) => {
                Self::step(appliance, repo).unwrap_or_else(|why| Step::Settled(Self::failure(&why)))
            }
            None => Step::Settled(Stamped::report(
                State::Off,
                "LosOS Repos is off on this box; changes are still committed here.",
            )),
        };
        if matches!(step, Step::Push(_)) {
            appliance.save_sync_report(&Stamped::report(
                State::Waiting,
                "The configuration is being copied to LosOS Repos. A new box's first copy takes a few minutes.",
            ))?;
        }
        Ok(Self { last, step })
    }

    pub(crate) fn has_a_push(&self) -> bool {
        matches!(self.step, Step::Push(_))
    }

    /// Make the push, when there is one.
    pub(crate) fn push<L: Losos>(self, appliance: &mut L) -> Self {
        let report = match self.step {
            Step::Push(push) => push
                .send(appliance)
                .unwrap_or_else(|why| Self::failure(&why)),
            Step::Settled(report) => report,
        };
        Self {
            last: self.last,
            step: Step::Settled(report),
        }
    }

    /// Keep the report, and answer with the History document.
    pub(crate) fn finish<L: Losos>(self, appliance: &mut L) -> anyhow::Result<Value> {
        if let Step::Settled(report) = &self.step {
            // Tried again every half minute, and said once.
            if *report.state() == State::Error && self.last.as_ref() != Some(report.detail()) {
                tracing::warn!(error = %report.detail(), "configuration sync failed");
            }
            appliance.save_sync_report(report)?;
        }
        cmd_config(appliance)
    }

    fn failure(why: &anyhow::Error) -> SyncReport {
        if why.downcast_ref::<NotUp>().is_some() {
            tracing::info!(reason = %why, "configuration sync: LosOS Repos is not up");
            return Stamped::report(State::Unavailable, why.to_string());
        }
        Stamped::report(State::Error, format!("{why:#}"))
    }

    /// Commit what is loose, make the owner's account and repository, fetch,
    /// then: ahead, a push. Behind, the pushed commit goes through the gates
    /// an Apply does ([`pull::Pull`]). Diverged, a report: this box never
    /// force-pushes over the owner's commits and never merges on its own.
    fn step<L: Losos>(appliance: &mut L, repo: &RepoConfig) -> anyhow::Result<Step> {
        // Damaged by a power cut, the repository is repaired here with the
        // files as they are. When its history could not be saved, a mirror
        // with the old one reports diverged, which the History pane explains.
        heal::Commit::of_loose_changes(appliance)?.make(appliance)?;
        let Some(head) = appliance.config_head()? else {
            return Ok(Step::Settled(Stamped::report(
                State::Error,
                "the configuration directory is not a git repository",
            )));
        };
        if repo.via_server() {
            ensure_owner(appliance, repo)?;
            ensure_repo(appliance, repo, head.branch())?;
        }

        let url = repo.remote();
        let remote = appliance.config_fetch(&url, head.branch())?;
        let (local_in_remote, remote_in_local) = match remote.as_deref() {
            Some(theirs) if theirs != *head.sha() => (
                appliance.config_is_ancestor(head.sha(), theirs)?,
                appliance.config_is_ancestor(theirs, head.sha())?,
            ),
            _ => (false, false),
        };
        let plan = SyncPlan::decide(
            Some(head.sha()),
            remote.as_deref(),
            local_in_remote,
            remote_in_local,
        );
        let mut report = match (plan, remote.as_deref()) {
            (SyncPlan::Push, _) => {
                return Ok(Step::Push(Push {
                    url,
                    branch: head.branch().clone(),
                    sha: head.sha().clone(),
                }))
            }
            (SyncPlan::FastForward, Some(theirs)) => pull::Pull::build()
.appliance(appliance)
.head(head.sha())
.remote(theirs)
.done()
            .take()?,
            (SyncPlan::Diverged, _) => Stamped::report(
                State::Diverged,
                "LosOS Repos and this box have each moved on, so the box keeps its own configuration. \
                 Reset the branch on LosOS Repos to the box's commit, or push again from a fresh clone.",
            ),
            (SyncPlan::Nothing | SyncPlan::FastForward, _) => {
                Stamped::report(State::Ok, "LosOS Repos has this box's configuration.")
            }
        };
        report.set_remote_head(remote);
        Ok(Step::Settled(report))
    }
}

#[cfg(test)]
pub(super) mod tests;
