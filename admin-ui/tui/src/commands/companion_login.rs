//! The companion's sign-in for `losos agents install`: the one kept, the
//! terminal's own sign-in traded for one, or an approval at `LosOS` Login.

use super::{link, Io, Target};
use crate::agents::companion::{self, Companion};
use crate::envelope::Transport;
use crate::graph::Ask;
use crate::oidc::Granted;
use crate::problem::Result;
use crate::tr;

impl Io {
    /// The companion for `host`, asking the person only when neither a kept
    /// sign-in nor the terminal's own will do.
    pub(super) fn companion_for(&mut self, host: &Target) -> Result<Companion> {
        if let Some(kept) = companion::get(self.keychain.as_ref(), &host.url)? {
            if *kept.tls_pin() == host.tls_pin && self.companion_known(host)? {
                self.line(tr!("tui.agents.reusing", url = &host.url));
                return Ok(kept);
            }
        }
        let made = match self.companion_vouched(host) {
            Some(made) => made,
            None => self.companion_approved(host)?,
        };
        companion::put(self.keychain.as_ref(), &made)?;
        self.line(tr!("tui.agents.signedIn", url = &host.url));
        Ok(made)
    }

    /// Whether the box still knows the kept companion. A box too old to say
    /// is no reason to replace it, so that problem is passed on.
    fn companion_known(&self, host: &Target) -> Result<bool> {
        match link(self, &host.url)?.query(Ask::Whoami) {
            Err(problem) if problem.code() == "losos::box" => Err(problem),
            told => Ok(told.is_ok()),
        }
    }

    /// From the terminal's sign-in to the same box. `None` without one, or
    /// from an older box, which still asks the person.
    fn companion_vouched(&self, host: &Target) -> Option<Companion> {
        let record = self.vault().get_host(&host.url).ok()??;
        if !record.login_session() || *record.tls_pin() != host.tls_pin {
            return None;
        }
        let token = self.box_link(&record).access_token().ok()?;
        let granted = Granted::exchange(
            &companion::http_for(host.tls_pin.as_deref()),
            &host.url,
            losos_access::COMPANION_CLIENT_ID,
            &token,
            losos_access::now_secs(),
        )
        .ok()?;
        Some(
            Companion::build()
                .url(host.url.clone())
                .tls_pin(host.tls_pin.clone())
                .access_token(granted.access_token().clone())
                .expires_at(granted.expires_at())
                .refresh_token(granted.into_refresh_token())
                .done(),
        )
    }

    /// From an approval in a browser.
    fn companion_approved(&mut self, host: &Target) -> Result<Companion> {
        let http = companion::http_for(host.tls_pin.as_deref());
        let code = companion::start(&http, &host.url)?;
        let heading = tr!("tui.agents.signIn", url = &host.url);
        self.ask_approval(&heading, code.link(), code.user_code());
        companion::finish(
            &http,
            &host.url,
            host.tls_pin.as_deref(),
            &code,
            losos_access::now_secs,
        )
    }
}
