//! One client as the clients file states it, and the rules it is held to
//! before [`super::clients::Clients`] takes it in.

use super::clients::{Client, GrantType};
use super::digest::Digest;
use alloc::string::String;
use alloc::vec::Vec;
use anyhow::{anyhow, bail};
use serde::Deserialize;

/// One client as the file states it.
#[derive(Debug, Deserialize, losos_fields::Fields)]
#[fields(get(id))]
#[serde(deny_unknown_fields)]
pub(super) struct Entry {
    id: String,
    name: String,
    #[serde(default)]
    grants: Vec<String>,
    #[serde(default)]
    scopes: Vec<String>,
    #[serde(default)]
    access_seconds: Option<u64>,
    #[serde(default)]
    refresh_seconds: Option<u64>,
    #[serde(default)]
    secret_digest_file: Option<String>,
    #[serde(default)]
    introspect: bool,
    #[serde(default)]
    web_session: bool,
    #[serde(default)]
    vouches_for: Vec<String>,
}

/// The file: `{"clients": [...]}`.
#[derive(Debug, Deserialize, losos_fields::Fields)]
#[fields(get, take)]
#[serde(deny_unknown_fields)]
pub(super) struct File {
    clients: Vec<Entry>,
}

/// The bounds the file is held to, in seconds.
#[derive(Debug, Clone, Copy)]
enum Bound {
    AccessShortest,
    AccessLongest,
    RefreshShortest,
    RefreshLongest,
}

impl Bound {
    fn seconds(self) -> u64 {
        match self {
            Self::AccessShortest => 60,
            Self::AccessLongest => 24 * 60 * 60,
            Self::RefreshShortest => 60 * 60,
            Self::RefreshLongest => 90 * 24 * 60 * 60,
        }
    }

    fn holds(low: Bound, high: Bound, value: u64) -> bool {
        (low.seconds()..=high.seconds()).contains(&value)
    }
}

impl Entry {
    fn word(text: &str, extra: &[u8]) -> bool {
        (1..=64).contains(&text.len())
            && text.bytes().all(|byte| {
                byte.is_ascii_lowercase() || byte.is_ascii_digit() || extra.contains(&byte)
            })
    }

    pub(super) fn check(
        entry: Entry,
        read: &impl Fn(&str) -> anyhow::Result<String>,
    ) -> anyhow::Result<Client> {
        if !Self::word(&entry.id, b"._-") {
            bail!("an id is 1 to 64 lower-case letters, digits, '.', '-' or '_'");
        }
        if entry.name.is_empty()
            || entry.name.len() > 80
            || entry.name.chars().any(char::is_control)
        {
            bail!("a name is 1 to 80 characters with no control characters");
        }
        if let Some(scope) = entry.scopes.iter().find(|scope| !Self::word(scope, b"_")) {
            bail!("the scope {scope:?} is not a scope name");
        }
        let grants = entry
            .grants
            .iter()
            .map(|name| GrantType::parse(name).ok_or_else(|| anyhow!("unknown grant {name:?}")))
            .collect::<anyhow::Result<Vec<_>>>()?;
        if entry.introspect {
            return Self::confidential(entry, grants, read);
        }
        Self::public(entry, grants)
    }

    fn confidential(
        entry: Entry,
        grants: Vec<GrantType>,
        read: &impl Fn(&str) -> anyhow::Result<String>,
    ) -> anyhow::Result<Client> {
        let Some(path) = entry.secret_digest_file else {
            bail!("a client that asks about tokens needs secret_digest_file");
        };
        if entry.web_session || !entry.vouches_for.is_empty() {
            bail!("a client that asks about tokens opens no session and vouches for nobody");
        }
        if !grants.is_empty() || entry.access_seconds.is_some() || entry.refresh_seconds.is_some() {
            bail!("a client that asks about tokens has no grants and no lifespans");
        }
        let text = read(&path)?;
        Ok(Client::build()
            .id(entry.id)
            .name(entry.name)
            .grants(grants)
            .scopes(entry.scopes)
            .access_seconds(0)
            .refresh_seconds(0)
            .secret(Some(Digest::parse(text.trim())?))
            .introspect(true)
            .web_session(false)
            .vouches_for(Vec::new())
            .done())
    }

    fn public(entry: Entry, grants: Vec<GrantType>) -> anyhow::Result<Client> {
        if entry.secret_digest_file.is_some() {
            bail!("only a client that asks about tokens has a secret");
        }
        if !grants.contains(&GrantType::DeviceCode) {
            bail!("a public client needs the device code grant");
        }
        let access = entry.access_seconds.unwrap_or_default();
        if !Bound::holds(Bound::AccessShortest, Bound::AccessLongest, access) {
            bail!("access_seconds is from 60 to 86400");
        }
        let refreshes = grants.contains(&GrantType::RefreshToken);
        let refresh = entry.refresh_seconds.unwrap_or_default();
        match (refreshes, entry.refresh_seconds) {
            (true, _) if !Bound::holds(Bound::RefreshShortest, Bound::RefreshLongest, refresh) => {
                bail!("refresh_seconds is from 3600 to 7776000")
            }
            (true, _) if !entry.scopes.iter().any(|scope| scope == "offline_access") => {
                bail!("a client that refreshes needs the offline_access scope")
            }
            (false, Some(_)) => bail!("refresh_seconds needs the refresh_token grant"),
            _ => {}
        }
        Ok(Client::build()
            .id(entry.id)
            .name(entry.name)
            .grants(grants)
            .scopes(entry.scopes)
            .access_seconds(access)
            .refresh_seconds(refresh)
            .secret(None)
            .introspect(false)
            .web_session(entry.web_session)
            .vouches_for(entry.vouches_for)
            .done())
    }
}
