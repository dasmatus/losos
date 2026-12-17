//! `losos login` for a box: compare its certificate with the one pinned
//! before, then sign in with `LosOS` Login's device code.

use std::io::Write as _;

use serde_json::Value;

use super::{colon_hex, group_pin, oauth_problem, same_pin, transport_for, Io};
use crate::http::{Http, Trust};
use crate::oidc::{self, DeviceCode, Granted};
use crate::problem::{Problem, Result};
use crate::theme::Theme;
use crate::tr;
use crate::tui::login::SignIn;
use crate::tui::panes::account_held;
use crate::tui::term;
use crate::vault::{HostKind, HostRecord, Vault};

impl Io {
    pub(super) fn login_box(
        &mut self,
        url: &str,
        tls_pin: Option<&str>,
        expected: Option<&str>,
        theme: Theme,
    ) -> Result<u8> {
        let vault = self.vault();
        let pinned = vault.get_host(url)?;
        let old = pinned.as_ref().and_then(|host| host.tls_pin.as_deref());
        if let (Some(old), Some(new)) = (old, tls_pin) {
            if !same_pin(old, new) {
                return Err(self.refuse_changed_certificate(url, old, new));
            }
        }
        let already = old.is_some_and(|old| tls_pin.is_some_and(|new| same_pin(old, new)));
        if let Some(pin) = tls_pin {
            if !already {
                self.confirm_certificate(url, pin, expected)?;
            }
        }
        let http = match tls_pin {
            Some(pin) => Http::new(Trust::Pinned(pin.to_string())),
            None => Http::new(Trust::Public),
        };
        let code = oidc::start(
            &http,
            url,
            losos_access::TUI_CLIENT_ID,
            "openid profile offline_access",
        )
        .map_err(|e| oauth_problem(url, e))?;
        let granted = self.grant(&http, url, &code, theme)?;
        vault.put_host(&HostRecord {
            url: url.to_string(),
            kind: HostKind::Box,
            fingerprint: String::new(),
            public_key: String::new(),
            token: String::new(),
            key_fingerprint: String::new(),
            tls_pin: tls_pin.map(str::to_string),
            edge_url: None,
            access_token: Some(granted.access_token),
            refresh_token: Some(granted.refresh_token),
            expires_at: Some(granted.expires_at),
        })?;
        self.greet(&vault, url)?;
        if let Some(pin) = tls_pin {
            self.line(tr!("tui.login.certificatePinned", pin = group_pin(pin)));
        }
        Ok(0)
    }

    /// Say why a changed certificate is refused, and the problem to exit with.
    fn refuse_changed_certificate(&mut self, url: &str, old: &str, new: &str) -> Problem {
        let text = [
            String::new(),
            tr!("tui.login.certChanged1"),
            tr!("tui.login.certChanged2", url = url),
            String::new(),
            format!("  {}  {}", tr!("tui.login.pinned"), colon_hex(old)),
            format!("  {}  {}", tr!("tui.login.served"), colon_hex(new)),
            String::new(),
            tr!("tui.login.changed3"),
            tr!("tui.login.changed4", url = url),
            String::new(),
        ]
        .join("\n");
        let _ = writeln!(self.err, "{text}");
        Problem::new("losos::certificate_changed", tr!("tui.login.refused")).exit(2)
    }

    /// Wait for the person to approve `code`: on a screen in a terminal, with
    /// the link and the code on stdout otherwise.
    fn grant(
        &mut self,
        http: &Http,
        url: &str,
        code: &DeviceCode,
        theme: Theme,
    ) -> Result<Granted> {
        if !self.terminal() {
            self.line(tr!("tui.login.signIn", url = url));
            self.line(format!("  {}", code.link()));
            self.line(tr!("tui.agents.signInCode", code = &code.user_code));
            return oidc::finish(
                http,
                url,
                losos_access::TUI_CLIENT_ID,
                code,
                losos_access::now_secs,
            )
            .map_err(|e| oauth_problem(url, e));
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let http = http.clone();
        let target = url.to_string();
        let pending = code.clone();
        std::thread::spawn(move || {
            let _ = tx.send(oidc::finish(
                &http,
                &target,
                losos_access::TUI_CLIENT_ID,
                &pending,
                losos_access::now_secs,
            ));
        });
        let mut screen = SignIn::waiting(
            url.to_string(),
            code.link().to_string(),
            code.user_code.clone(),
            rx,
        );
        term::run(&mut screen, theme)?;
        match screen.granted {
            Some(granted) if !screen.cancelled => granted.map_err(|e| oauth_problem(url, e)),
            _ => Err(Problem::cancelled()),
        }
    }

    /// Who the box says the person is, now that the tokens are kept.
    fn greet(&mut self, vault: &Vault, url: &str) -> Result<()> {
        let transport = transport_for(self, &vault.get_host(url)?.expect("just stored"))?;
        match transport.get("/api/me") {
            Ok(me) => {
                let name = me.get("name").and_then(Value::as_str).unwrap_or("");
                let role = me.get("role").and_then(Value::as_str).unwrap_or("");
                if name.is_empty() {
                    self.line(tr!("tui.login.boxDonePlain", url = url));
                } else {
                    self.line(tr!(
                        "tui.login.boxDone",
                        url = url,
                        name = name,
                        role = role
                    ));
                }
                if account_held(&me) {
                    self.line(tr!("tui.login.held"));
                }
            }
            Err(_) => self.line(tr!("tui.login.boxDonePlain", url = url)),
        }
        Ok(())
    }

    fn confirm_certificate(&mut self, url: &str, pin: &str, expected: Option<&str>) -> Result<()> {
        let shown = colon_hex(pin);
        if let Some(expected) = expected {
            if !same_pin(expected, pin) {
                return Err(Problem::new(
                    "losos::certificate",
                    tr!("tui.login.certMismatch", pin = &shown),
                )
                .exit(2));
            }
            return Ok(());
        }
        if self.terminal() {
            self.line(tr!("tui.agents.certificate", url = url, pin = &shown));
            if !self.ask(&tr!("tui.login.askCertificate"))? {
                return Err(Problem::new(
                    "losos::certificate",
                    tr!("tui.agents.certificateRefused"),
                ));
            }
            return Ok(());
        }
        Err(Problem::new(
            "losos::certificate",
            tr!("tui.login.needsCertificate", pin = &shown),
        ))
    }
}
