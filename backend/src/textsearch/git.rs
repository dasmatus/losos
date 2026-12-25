//! Text in LosOS Repos: `git grep` over the default branch of every repository,
//! at query time.
//!
//! LosOS Repos keeps bare repositories at `<root>/<owner>/<name>.git`. Each one
//! gets one `git grep` on `HEAD`, which in a bare repository is the default
//! branch, and the search stops at the hit limit or the deadline, whichever
//! comes first. Wikis (`<name>.wiki.git`) are left out.

use super::{mark, run_capped, GitHit};
use losos_search_core::grep::{Grep, GrepLimit};
use losos_search_core::repository::RepositoryName;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// Every repository under `root`, as (owner, name, path), sorted.
pub fn repositories(root: &Path) -> Vec<(String, String, PathBuf)> {
    let mut found = Vec::new();
    let Ok(owners) = std::fs::read_dir(root) else {
        return found;
    };
    for owner in owners.flatten() {
        let Some(owner_name) = owner.file_name().to_str().map(str::to_string) else {
            continue;
        };
        if !RepositoryName::plain(&owner_name) || !owner.path().is_dir() {
            continue;
        }
        let Ok(repos) = std::fs::read_dir(owner.path()) else {
            continue;
        };
        for repo in repos.flatten() {
            let Some(dir) = repo.file_name().to_str().map(str::to_string) else {
                continue;
            };
            let Some(name) = RepositoryName::of_folder(&dir) else {
                continue;
            };
            if !repo.path().is_dir() {
                continue;
            }
            found.push((owner_name.clone(), name.to_string(), repo.path()));
        }
    }
    found.sort();
    found
}

fn git(git: &Path, repo: &Path) -> Command {
    let mut cmd = Command::new(git);
    cmd.arg("-C")
        .arg(repo)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_TERMINAL_PROMPT", "0");
    cmd
}

/// Lines on the default branches that contain every one of `terms`,
/// ignoring case, at most `limit`, found before `deadline`.
#[must_use]
pub fn search(
    root: &Path,
    git_bin: &Path,
    terms: &[String],
    limit: usize,
    deadline: Instant,
) -> Vec<GitHit> {
    let mut hits = Vec::new();
    if terms.is_empty() {
        return hits;
    }
    for (owner, repo, path) in repositories(root) {
        if hits.len() >= limit || Instant::now() >= deadline {
            break;
        }
        let branch_deadline = deadline.min(Instant::now() + Duration::from_secs(1));
        let Ok(Some((status, out))) = run_capped(
            git(git_bin, &path).args(["symbolic-ref", "--short", "HEAD"]),
            256,
            branch_deadline,
        ) else {
            continue;
        };
        let branch = String::from_utf8_lossy(&out).trim().to_string();
        if !status.success() || branch.is_empty() {
            continue;
        }
        let mut cmd = git(git_bin, &path);
        cmd.args(Grep::args(terms));
        // Exit 1 is "nothing matched"; an empty repository has no HEAD and
        // fails, which is the same answer here.
        let Ok(Some((status, out))) = run_capped(&mut cmd, GrepLimit::Output as usize, deadline)
        else {
            continue;
        };
        if !status.success() && out.is_empty() {
            continue;
        }
        for (file, line, text) in Grep::rows(&out) {
            if hits.len() >= limit {
                break;
            }
            hits.push(GitHit {
                owner: owner.clone(),
                repo: repo.clone(),
                branch: branch.clone(),
                path: file,
                line,
                snippet: mark(&text, terms, GrepLimit::LineWidth as usize),
            });
        }
    }
    hits
}

#[cfg(test)]
mod tests;
