//! Each person's name and address from LosOS Login, in LosOS Repos.
//!
//! Both apps make a person's account at their first sign-in through LosOS
//! Login (`modules/app-sign-in.nix`), with the name nginx passes on. LosOS
//! Cloud takes the name and address again with every request; LosOS Repos
//! does at every later sign-in, but the owner's LosOS Repos account, which
//! this daemon makes before anyone signs in (`crate::config_repo`), never
//! had them. So this daemon sets them in LosOS Repos itself: for everyone
//! when it starts, and for one person when they are added or change their
//! details on their own account.
//!
//! An app that is not up yet is asked again later; an account an app has
//! not made yet is left to that first sign-in.

use crate::losos::Losos;

/// One person as the two apps should show them.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(build)]
pub struct Profile {
    /// Their account in both apps: the owner's own for the person who
    /// claimed the box, their sign-in name for everyone else.
    account: String,
    name: String,
    email: String,
}

impl Profile {
    /// `person`'s account in both apps.
    pub(crate) fn account_of(person: &crate::people::Listed) -> String {
        if person.groups().iter().any(|g| g == crate::people::OWNER) {
            OWNER_ACCOUNT.to_string()
        } else {
            person.name().clone()
        }
    }
}

/// What the apps should show for `person`.
pub(crate) fn profile(person: &crate::people::Listed) -> Profile {
    let name = match person.display_name().trim() {
        "" => person.name().clone(),
        shown => shown.to_string(),
    };
    Profile {
        account: Profile::account_of(person),
        name,
        email: person.email().trim().to_string(),
    }
}

/// `modules/app-sign-in.nix`, `ownerAccount`.
pub const OWNER_ACCOUNT: &str = "notshared";

/// How one app took a profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The app shows it now.
    Set,
    /// The app does not run on this box.
    Off,
}

/// Give `who` their name and address in LosOS Repos, making the account if
/// they have none yet. `Err` when LosOS Repos could not be asked, or refused.
pub(crate) fn git<L: Losos>(l: &mut L, who: &Profile) -> anyhow::Result<Outcome> {
    let op = crate::config_repo::GitOp::EnsureUser {
        login: who.account.clone(),
        full_name: who.name.clone(),
        email: who.email.clone(),
        admin: None,
    };
    match l.git_request(&op) {
        Ok((code, _)) if (200..300).contains(&code) => Ok(Outcome::Set),
        Ok((code, body)) => {
            let answer = crate::config_repo::Answer::read(code, &body);
            anyhow::bail!("LosOS Repos refused {}'s name: {answer:?}", who.account)
        }
        Err(e) if e.is::<crate::config_repo::NotUp>() => Err(e),
        // No LosOS Repos on this box (no configuration repository either).
        Err(_) => Ok(Outcome::Off),
    }
}

/// One person. True when nothing is left to do for them.
pub fn sync<L: Losos>(l: &mut L, who: &Profile) -> bool {
    match git(l, who) {
        Ok(_) => true,
        Err(e) => {
            tracing::info!(app = "LosOS Repos", account = %who.account, error = %e, "a name waits for its app");
            false
        }
    }
}

#[cfg(test)]
mod tests;
