//! The code owners of a pull request: the people its base branch's
//! `CODEOWNERS` names for the files it changes.

use super::Pulls;
use crate::forge::auth::Caller;
use crate::forge::db::{Issue, Permission, User};
use losos_forge_core::owners::CodeOwners;
use losos_forge_core::pulls::Rights;

impl Pulls<'_> {
    /// The rules on the branch `pull` goes into; none without the file.
    fn owner_rules(&self, pull: &Issue) -> anyhow::Result<CodeOwners> {
        let (git, dir) = (self.state().git(), self.dir());
        let base = match pull.base_branch().as_deref() {
            Some(branch) => self.commit(branch)?,
            None => None,
        };
        let Some(base) = base else {
            return Ok(CodeOwners::default());
        };
        for place in CodeOwners::places() {
            let entries = git.ls_tree(&dir, &base, place)?;
            let file = entries
                .iter()
                .find(|entry| *entry.path() == place && entry.kind() == "blob");
            if let Some(file) = file {
                let (bytes, _) = git.blob(&dir, file.oid(), CodeOwners::longest())?;
                return Ok(CodeOwners::parse(&String::from_utf8_lossy(&bytes)));
            }
        }
        Ok(CodeOwners::default())
    }

    /// The files `pull` changes; a renamed one under both of its names.
    fn changed_paths(&self, pull: &Issue) -> anyhow::Result<Vec<String>> {
        let (git, dir) = (self.state().git(), self.dir());
        let ends = self.ends(pull)?;
        let Some((head, base)) = ends.both() else {
            return Ok(Vec::new());
        };
        let left = git.merge_base(&dir, base, head)?;
        git.changed_paths(&dir, left.as_deref().unwrap_or(base), head)
    }

    /// The people the rules name for its files who may push here.
    pub(super) fn code_owners(&self, pull: &Issue) -> anyhow::Result<Vec<User>> {
        let rules = self.owner_rules(pull)?;
        let mut owners = Vec::new();
        for login in rules.of_all(&self.changed_paths(pull)?) {
            if let Some(user) = self.state().store().user(login)? {
                if self.permission(&user)? >= Permission::Write {
                    owners.push(user);
                }
            }
        }
        Ok(owners)
    }

    pub(super) fn permission(&self, user: &User) -> anyhow::Result<Permission> {
        let caller = Caller::person(user.clone());
        self.state().store().permission_of(&caller, self.repo())
    }

    /// Whether `user` may close `pull` in favour of another one: its author,
    /// or the code owner of every file it changes.
    pub(super) fn may_replace(&self, pull: &Issue, user: &User) -> anyhow::Result<bool> {
        let rights = Rights::new(user.login(), self.permission(user)?);
        if rights.replace(pull, false) {
            return Ok(true);
        }
        let paths = self.changed_paths(pull)?;
        let rules = self.owner_rules(pull)?;
        let owns = rules.owns_all(user.login(), self.repo().owner(), &paths);
        Ok(rights.replace(pull, owns))
    }

    /// Ask the code owners who have neither been asked nor answered yet; of a
    /// draft nobody is asked. A failure is a line in the log: the pull request is there either way.
    pub(super) fn ask_owners(&self, pull: &Issue, asker: Option<&User>) {
        if let Err(error) = self.try_ask_owners(pull, asker) {
            tracing::warn!(error = ?error, number = pull.number(), "could not ask the code owners");
        }
    }

    fn try_ask_owners(&self, pull: &Issue, asker: Option<&User>) -> anyhow::Result<()> {
        if pull.draft() {
            return Ok(());
        }
        let store = self.state().store();
        let requests = store.review_requests(pull.id())?;
        let answered = store.reviews(pull.id())?;
        for owner in self.code_owners(pull)? {
            let known = owner.login() == pull.poster()
                || requests.iter().any(|user| user.id() == owner.id())
                || answered
                    .iter()
                    .any(|review| review.reviewer() == owner.login());
            if !known {
                store.request_review(pull.id(), owner.id(), asker.map(User::id))?;
                self.review_requested(pull, &owner);
            }
        }
        Ok(())
    }
}
