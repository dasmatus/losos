//! The fake's git: app versions in its object store and the history of
//! a commit.

use super::{FakeAppCommit, FakeLosos};

impl FakeLosos {
    /// Make an app version in the store and return its sha.
    pub fn app_commit_object(
        &mut self,
        parent: Option<String>,
        files: &[(&str, String)],
        subject: &str,
        body: &str,
    ) -> String {
        let sha = format!("{:040x}", 0xa000_0000_u64 + self.app_commits.len() as u64);
        self.app_commits.insert(
            sha.clone(),
            FakeAppCommit::build()
                .parent(parent)
                .files(
                    files
                        .iter()
                        .map(|(n, t)| (n.to_string(), t.clone()))
                        .collect(),
                )
                .subject(subject.to_string())
                .body(body.to_string())
                .done(),
        );
        sha
    }

    /// What a clone pushing to `url` does: a version on top of the
    /// remote's branch with `files` changed.
    pub fn push_from_clone(&mut self, url: &str, changed: &[(&str, String)]) -> String {
        let parent = self.app_remotes.get(url).cloned();
        let mut files: Vec<(String, String)> = parent
            .as_ref()
            .and_then(|p| self.app_commits.get(p))
            .map_or_default(|c| c.files().clone().into_iter().collect());
        for (name, text) in changed {
            files.retain(|(n, _)| n != name);
            files.push((name.to_string(), text.clone()));
        }
        let refs: Vec<(&str, String)> =
            files.iter().map(|(n, t)| (n.as_str(), t.clone())).collect();
        let sha = self.app_commit_object(parent, &refs, "Pushed from a clone", "");
        self.app_remotes.insert(url.to_string(), sha.clone());
        sha
    }

    pub(crate) fn app_history(&self, of: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut at = Some(of.to_string());
        while let Some(sha) = at {
            at = self.app_commits.get(&sha).and_then(|c| c.parent().clone());
            out.push(sha);
        }
        out
    }

    /// The commits a sha has behind it (and itself), from whichever side of
    /// the fake knows it; empty for a sha nobody has.
    pub(crate) fn history(&self, sha: &str) -> Vec<String> {
        if let Some(i) = self.commits.iter().position(|c| *c.sha() == sha) {
            return self.commits[..=i].iter().map(|c| c.sha().clone()).collect();
        }
        if let Some(i) = self.remote_commits.iter().position(|c| c == sha) {
            return self.remote_commits[..=i].to_vec();
        }
        Vec::new()
    }
}
