//! What an address names: a repository, or a person or group and every
//! repository of theirs.

use super::forge::Forge;
use crate::forge::fail::Fail;
use crate::forge::Outside;
use losos_forge_core::import::{
    About, Address, Group, NewImport, Person, Question, Site, Source, Trouble, Whose,
};
use losos_forge_core::outside::Ask;
use serde_json::Value;

/// What was found, and where to ask for more.
pub(super) struct Found {
    forge: Forge,
    repos: Vec<About>,
    /// The address is of whoever has them, not of the only one.
    profile: bool,
}

impl Found {
    pub(super) const fn forge(&self) -> &Forge {
        &self.forge
    }

    pub(super) const fn is_profile(&self) -> bool {
        self.profile
    }

    pub(super) fn repos(&self) -> &[About] {
        &self.repos
    }

    /// Ask `address` what it is.
    pub(super) fn at(
        outside: &Outside,
        address: &Address,
        token: Option<String>,
    ) -> Result<Found, Fail> {
        let refused = |trouble| NewImport::refused(Site::called(address.host()), trouble);
        let site = Self::site(outside, address).map_err(refused)?;
        let source = Source::new(site, address);
        NewImport::check_token(&source, token.as_deref())?;
        let forge = Forge::new(outside.clone(), source, token);
        let (profile, repos) = Self::ask(&forge).map_err(|trouble| {
            // Somebody without a token can do nothing about a wrong one.
            let hidden = trouble == Trouble::Token && !forge.has_token();
            refused(if hidden { Trouble::Missing } else { trouble })
        })?;
        Ok(Found {
            forge,
            repos,
            profile,
        })
    }

    /// Which kind of site it is. A host nobody knows is asked for its
    /// version the way Forgejo and GitLab are; the rest is plain git.
    fn site(outside: &Outside, address: &Address) -> Result<Site, Trouble> {
        if let Some(site) = Site::known(address.host()) {
            return Ok(site);
        }
        for site in [Site::Forgejo, Site::Gitlab] {
            let answer = outside.ask(&Ask::Page {
                source: Source::new(site, address),
                path: "/version".into(),
                token: None,
            });
            if answer.status() == 0 {
                return Err(Trouble::Network);
            }
            if site.is_shown_by(&answer) {
                return Ok(site);
            }
        }
        Ok(Site::Git)
    }

    fn ask(forge: &Forge) -> Result<(bool, Vec<About>), Trouble> {
        let source = forge.source();
        if source.is_deep() || source.site() == Site::Git {
            return match forge.about() {
                // On GitLab a group may be in a group.
                Err(Trouble::Missing) if source.site() == Site::Gitlab => {
                    forge.one::<Group>(&Question::Owner)?;
                    Ok((true, Self::theirs(forge, Whose::Group)?))
                }
                about => Ok((false, vec![about?])),
            };
        }
        let whose = Self::whose(forge)?;
        Ok((true, Self::theirs(forge, whose)?))
    }

    /// How the repositories of the one the address names are asked for.
    fn whose(forge: &Forge) -> Result<Whose, Trouble> {
        match forge.source().site() {
            Site::Bitbucket | Site::Git => Ok(Whose::Group),
            Site::Gitlab => match forge.one::<Group>(&Question::Owner) {
                Ok(_) => Ok(Whose::Group),
                Err(Trouble::Missing) => {
                    let people = forge.list::<Person>(&Question::People)?.into_entries();
                    let person = people.first().ok_or(Trouble::Missing)?;
                    Ok(Whose::Number(person.id()))
                }
                Err(trouble) => Err(trouble),
            },
            Site::Forgejo => forge.one::<Person>(&Question::Owner).map(|_| Whose::Person),
            Site::Github => {
                let owner: Person = forge.one(&Question::Owner)?;
                if owner.is_group() {
                    return Ok(Whose::Group);
                }
                // GitHub lists private ones only to whose they are.
                let mine = forge.has_token()
                    && forge
                        .one::<Person>(&Question::Me)?
                        .is(forge.source().path());
                Ok(if mine { Whose::Mine } else { Whose::Person })
            }
        }
    }

    /// Every repository of theirs, a page after another.
    fn theirs(forge: &Forge, whose: Whose) -> Result<Vec<About>, Trouble> {
        let mut all = Vec::new();
        for page in 1..=Self::most_pages() {
            let listed = forge.list::<Value>(&Question::Theirs(whose, page))?;
            let more = listed.more();
            let records = listed.into_entries().into_iter();
            all.extend(records.filter_map(|one| About::read(forge.source(), one)));
            if !more {
                break;
            }
        }
        Ok(all)
    }

    /// Where the list of one profile is cut, so that it ends.
    const fn most_pages() -> usize {
        40
    }
}
