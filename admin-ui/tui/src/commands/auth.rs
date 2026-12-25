//! `losos auth`: `login` and `logout` as the top-level commands run them,
//! who is signed in, and the box's access token for a program beside this
//! one.

use serde_json::Value;

use super::{pick_host, transport_for, Event, Io};
use crate::agents::companion;
use crate::box_session::{BoxLink, Lock};
use crate::cli::AuthCommand;
use crate::graph::Ask;
use crate::oidc;
use crate::problem::{Problem, Result};
use crate::theme::Theme;
use crate::tr;
use crate::vault::{HostKind, HostRecord};

impl Io {
    pub(super) fn auth(
        &mut self,
        command: AuthCommand,
        host: Option<&str>,
        theme: Theme,
    ) -> Result<u8> {
        match command {
            AuthCommand::Login {
                url,
                key,
                fingerprint,
            } => {
                let url = self.auth_url(url.as_deref().or(host))?;
                self.login(&url, key.as_deref(), fingerprint.as_deref(), theme)
            }
            AuthCommand::Logout { url } => {
                let url = self.auth_url(url.as_deref().or(host))?;
                self.logout(&url)
            }
            AuthCommand::Status => self.auth_status(host),
            AuthCommand::Token => self.auth_token(host),
        }
    }

    /// The address given, else the only host the keychain holds.
    fn auth_url(&self, given: Option<&str>) -> Result<String> {
        match given {
            Some(url) => Ok(url.to_string()),
            None => Ok(pick_host(&self.vault(), None, None)?.into_url()),
        }
    }

    /// Who the box says is signed in; a dead sign-in is the box's refusal.
    fn auth_status(&mut self, host: Option<&str>) -> Result<u8> {
        let record = pick_host(&self.vault(), host, Some(HostKind::Box))?;
        let me = transport_for(self, &record)?.query(Ask::Whoami)?;
        self.say_who(record.url(), &me);
        Ok(0)
    }

    /// The access token of a box's sign-in, renewed first when it is about
    /// to run out. An edge's token signs nothing without its key.
    fn auth_token(&mut self, host: Option<&str>) -> Result<u8> {
        let record = pick_host(&self.vault(), host, Some(HostKind::Box))?;
        if !record.login_session() {
            let ended = tr!("tui.login.ended", url = record.url());
            return Err(Problem::new("losos::login", ended)
                .help(tr!("tui.login.endedHelp", url = record.url())));
        }
        let token = self.box_link(&record).access_token()?;
        let text = token.clone();
        self.tell(&Event::Token { token }, text);
        Ok(0)
    }

    /// The calls to a box this computer signed in to.
    pub(super) fn box_link(&self, record: &HostRecord) -> BoxLink {
        BoxLink::new(
            self.keychain.clone(),
            record.url(),
            Lock::path_for(&self.env, record.url()),
            losos_access::now_secs,
        )
    }

    /// The name and the role in what [`Ask::Whoami`] answered.
    pub(super) fn say_who(&mut self, url: &str, me: &Value) {
        let field = |key: &str| me.get(key).and_then(Value::as_str).unwrap_or("");
        let (name, role) = (field("name").to_string(), field("role").to_string());
        let text = if name.is_empty() {
            tr!("tui.login.boxDonePlain", url = url)
        } else {
            tr!("tui.login.boxDone", url = url, name = &name, role = &role)
        };
        let url = url.to_string();
        self.tell(&Event::SignedIn { url, name, role }, text);
    }

    /// Forget the host at `raw`, handing a box's tokens back to it first.
    pub(super) fn logout(&mut self, raw: &str) -> Result<u8> {
        let url = super::parse_url(raw)?;
        let vault = self.vault();
        let Some(host) = vault.get_host(&url)? else {
            return Err(Problem::new(
                "losos::host",
                tr!("tui.host.unknown", url = &url),
            ));
        };
        let key = if host.login_session() {
            let http = companion::http_for(host.tls_pin().as_deref());
            let told = oidc::Granted::revoke(
                &http,
                &url,
                losos_access::TUI_CLIENT_ID,
                host.access_token().as_deref().unwrap_or(""),
                host.refresh_token().as_deref().unwrap_or(""),
            );
            if told {
                "tui.logout.login"
            } else {
                "tui.logout.loginLocal"
            }
        } else if host.legacy_box() {
            "tui.logout.legacy"
        } else {
            "tui.logout.done"
        };
        vault.remove_host(&url)?;
        self.line(tr!(key, url = &url));
        Ok(0)
    }
}
