//! `losos login`: an edge signs its calls with the envelope, so its host
//! key is pinned and a token is kept with the key that signs. A box is
//! handed on to [`super::login_box`].

use std::io::Write as _;

use losos_access::UserKey;

use super::{fetch_host_key, group_pin, is_token, parse_url, probe_box, stored_keys, Io};
use crate::problem::{Problem, Result};
use crate::theme::Theme;
use crate::tr;
use crate::vault::{group_fingerprint, same_fingerprint, HostRecord};

impl Io {
    pub(super) fn login(
        &mut self,
        raw: &str,
        wanted_key: Option<&str>,
        expected: Option<&str>,
        theme: Theme,
    ) -> Result<u8> {
        let url = parse_url(raw)?;
        let Some(served) = fetch_host_key(&url)? else {
            let tls_pin = probe_box(&url)?;
            return self.login_box(&url, tls_pin.as_deref(), expected, theme);
        };
        let vault = self.vault();
        let pinned = vault.get_host(&url)?;
        if let Some(pinned) = &pinned {
            if !same_fingerprint(pinned.fingerprint(), &served.fingerprint) {
                return Err(self.refuse_changed_key(
                    &url,
                    pinned.fingerprint(),
                    &served.fingerprint,
                ));
            }
        }
        let keys = stored_keys(&vault)?;
        if keys.is_empty() {
            return Err(Problem::new("losos::key", tr!("tui.login.noKeys")));
        }
        let key_fingerprint = wanted_key
            .map(|wanted| Io::pick_key(&keys, wanted))
            .transpose()?;
        if let Some(expected) = expected {
            if !same_fingerprint(expected, &served.fingerprint) {
                return Err(Problem::new(
                    "losos::host_key",
                    tr!(
                        "tui.login.flagMismatch",
                        served = group_fingerprint(&served.fingerprint)
                    ),
                )
                .exit(2));
            }
        }
        let confirmed = expected.is_some()
            || pinned
                .as_ref()
                .is_some_and(|p| same_fingerprint(p.fingerprint(), &served.fingerprint));
        let (token, key_fingerprint) = if self.terminal() {
            Io::ask_token(&url, &served, &keys, confirmed, key_fingerprint, theme)?
        } else {
            self.piped_token(&served, &keys, confirmed, key_fingerprint)?
        };
        let token = token.trim().to_string();
        if !is_token(&token) {
            return Err(Problem::new("losos::token", tr!("tui.login.badToken")));
        }
        vault.put_host(
            &HostRecord::build()
                .url(url.clone())
                .kind(served.kind)
                .fingerprint(served.fingerprint)
                .public_key(served.public_key)
                .token(token)
                .key_fingerprint(key_fingerprint)
                .tls_pin(served.tls_pin.clone())
                .edge_url(served.edge_url.clone())
                .access_token(None)
                .refresh_token(None)
                .expires_at(None)
                .done(),
        )?;
        self.line(tr!("tui.login.done", url = &url, kind = served.kind.word()));
        if let Some(pin) = served.tls_pin {
            self.line(tr!("tui.login.certificatePinned", pin = group_pin(&pin)));
        }
        if let Some(edge) = served.edge_url {
            self.line(tr!("tui.login.edgeUrl", url = &edge));
        }
        Ok(0)
    }

    /// Say why a changed host key is refused, and the problem to exit with.
    fn refuse_changed_key(&mut self, url: &str, pinned: &str, served: &str) -> Problem {
        let text = [
            String::new(),
            tr!("tui.login.changed1"),
            tr!("tui.login.changed2", url = url),
            String::new(),
            format!(
                "  {}  {}",
                tr!("tui.login.pinned"),
                group_fingerprint(pinned)
            ),
            format!(
                "  {}  {}",
                tr!("tui.login.served"),
                group_fingerprint(served)
            ),
            String::new(),
            tr!("tui.login.changed3"),
            tr!("tui.login.changed4", url = url),
            String::new(),
        ]
        .join("\n");
        let _ = writeln!(self.err, "{text}");
        Problem::new("losos::host_key_changed", tr!("tui.login.refused")).exit(2)
    }

    /// The stored key `--key` names, whole or by the end of its fingerprint.
    fn pick_key(keys: &[UserKey], wanted: &str) -> Result<String> {
        let compact: String = wanted
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
            .to_ascii_uppercase();
        keys.iter()
            .find(|k| {
                same_fingerprint(k.fingerprint(), wanted)
                    || (!compact.is_empty() && k.fingerprint().ends_with(&compact))
            })
            .map(|found| found.fingerprint().to_string())
            .ok_or_else(|| {
                Problem::new(
                    "losos::key",
                    tr!("tui.login.keyNotStored", fingerprint = wanted),
                )
            })
    }
}
