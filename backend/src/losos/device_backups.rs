//! The two credentials a computer's backups need, minted for the person
//! LosOS Login signed the backups in as (`POST /api/devices/backups`).

use super::{ensure_owner, refusal_sentence, Losos};
use crate::config_repo::RepoConfig;
use crate::devices::{
    credential_name, dav_path, interpret_app_password, interpret_token, validate_device, Minted,
    REPOS_PATH,
};
use crate::pins::CloudRequest;
use serde_json::{json, Value};

/// The LosOS Repos half of a mint: not asked for (`only` named LosOS
/// Cloud), off on this box, or what LosOS Repos answered.
enum Repos {
    NotAsked,
    Off,
    Asked(Minted),
}

/// One mint: who it is for, under which account, and the credentials' name.
pub struct Backups<'a, L: Losos> {
    pub(super) appliance: &'a mut L,
    person: &'a crate::people::Person,
    owner: bool,
    account: String,
    name: String,
}

impl<'a, L: Losos> Backups<'a, L> {
    /// Mint both credentials for `device`, as [`super::cmd_device_backups`],
    /// or only the one `only` names (`cloud` or `repos`).
    /// # Errors
    /// When no credential asked for can be made.
    pub fn mint(
        appliance: &'a mut L,
        person: &'a crate::people::Person,
        device: &str,
        only: Option<&str>,
    ) -> anyhow::Result<Value> {
        let device = validate_device(device).map_err(|error| anyhow::anyhow!(error))?;
        let owner = person
            .groups
            .iter()
            .any(|group| group == crate::people::OWNER);
        let account = if owner {
            crate::app_names::OWNER_ACCOUNT.to_string()
        } else {
            person.name.clone()
        };
        let name = credential_name(&device);
        let mut backups = Backups {
            appliance,
            person,
            owner,
            account,
            name,
        };
        let cloud = (only != Some("repos")).then(|| backups.cloud());
        let (git, git_account) = if only == Some("cloud") {
            (Repos::NotAsked, String::new())
        } else {
            let (git, account) = backups.git();
            (git.map_or(Repos::Off, Repos::Asked), account)
        };
        let out = backups.answer(cloud, git, &git_account)?;
        tracing::info!(
            device = device.as_str(),
            person = person.name.as_str(),
            "backup credentials made"
        );
        Ok(out)
    }

    /// The LosOS Cloud app password.
    fn cloud(&mut self) -> Minted {
        // LosOS Cloud makes an account the first time LosOS Login sends the
        // person, as `crate::cloud_share` does for the share; the owner's is
        // always there.
        if !self.owner {
            let arrive = CloudRequest::Arrive {
                user: &self.account,
                display_name: &self.person.display_name,
            };
            if let Err(error) = self.appliance.cloud_request(&arrive) {
                tracing::info!(?error, "LosOS Cloud could not be reached for a new account");
            }
        }
        match self.appliance.cloud_request(&CloudRequest::MintKey {
            user: &self.account,
            device: &self.name,
        }) {
            Ok((status, body)) => interpret_app_password(status, &String::from_utf8_lossy(&body)),
            Err(error) => {
                tracing::info!(
                    ?error,
                    "the app password request could not reach LosOS Cloud"
                );
                Minted::Unavailable(
                    "LosOS Cloud could not be reached. It may still be starting.".to_string(),
                )
            }
        }
    }

    /// The LosOS Repos token, `None` on a box without LosOS Repos, and the
    /// account it is for.
    fn git(&mut self) -> (Option<Minted>, String) {
        // The owner's LosOS Repos account is the configuration repository's
        // owner, as `cmd_device_git` makes its tokens for.
        let mut git_account = self.account.clone();
        let Some(repo) = self.appliance.config_repo().filter(RepoConfig::via_server) else {
            return (None, git_account);
        };
        if self.owner {
            git_account.clone_from(&repo.owner);
        }
        let unavailable = || {
            Minted::Unavailable(
                "LosOS Repos could not be reached. It may still be starting.".to_string(),
            )
        };
        if let Err(error) = self.git_account(&repo) {
            tracing::info!(?error, "LosOS Repos could not make the account");
            return (Some(unavailable()), git_account);
        }
        let ask = crate::config_repo::GitOp::CreateToken {
            login: git_account.clone(),
            name: self.name.clone(),
            scopes: crate::devices::GIT_SCOPES,
        };
        let minted = match self.appliance.git_request(&ask) {
            Ok((status, body)) => interpret_token(status, &body),
            Err(error) => {
                tracing::info!(?error, "the token request could not reach LosOS Repos");
                unavailable()
            }
        };
        (Some(minted), git_account)
    }

    /// Make sure the person's LosOS Repos account is there.
    fn git_account(&mut self, repo: &RepoConfig) -> anyhow::Result<()> {
        if self.owner {
            return ensure_owner(self.appliance, repo);
        }
        let profile = crate::app_names::Profile {
            account: self.account.clone(),
            name: match self.person.display_name.trim() {
                "" => self.person.name.clone(),
                shown => shown.to_string(),
            },
            email: String::new(),
        };
        crate::app_names::git(self.appliance, &profile).map(|_| ())
    }

    /// The answer the computer gets, or why there is none; `cloud: None` was not asked.
    fn answer(
        &self,
        cloud: Option<Minted>,
        git: Repos,
        git_account: &str,
    ) -> anyhow::Result<Value> {
        let mut out = json!({ "cloud": null, "repos": null });
        let mut why = Vec::new();
        // Only LosOS Repos asked for, on a box without it: `reposOff` says so.
        let repos_off_alone = cloud.is_none() && matches!(git, Repos::Off);
        match cloud {
            None => {}
            Some(Minted::Credential(app_password)) => {
                out["cloud"] = json!({
                    "user": self.account,
                    "appPassword": app_password,
                    "path": dav_path(&self.account),
                });
            }
            Some(other) => why.push(refusal_sentence(other)),
        }
        match git {
            Repos::Off => out["reposOff"] = Value::Bool(true),
            Repos::NotAsked => {}
            Repos::Asked(Minted::Credential(token)) => {
                out["repos"] = json!({ "user": git_account, "token": token, "path": REPOS_PATH });
            }
            Repos::Asked(other) => why.push(refusal_sentence(other)),
        }
        if out["cloud"].is_null() && out["repos"].is_null() && !repos_off_alone {
            return Err(crate::setup::NotReady(why.join(" ")).into());
        }
        if !why.is_empty() {
            out["problems"] = json!(why);
        }
        Ok(out)
    }
}

pub mod ask;
#[cfg(test)]
mod tests;
