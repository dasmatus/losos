//! Signing in with `losos auth login`, and handing that sign-in to the web
//! view, so the person signs in once for both.

use losos::app::Client;
use losos::commands::Event;
use tauri::webview::cookie::SameSite;
use tauri::webview::Cookie;

use crate::open::Open;
use crate::work::Work;
use crate::Failure;

impl Work {
    /// Sign in: a session `losos` already has opens the box, otherwise the
    /// window goes to `LosOS` Login and the rest happens once it is allowed.
    pub(crate) fn sign_in(self) -> Result<(), Failure> {
        match self.drive(&["auth", "status", "--host", self.place().url()]) {
            Ok(events) => {
                self.signed_in(&events)?;
                return Open::navigate(self.window(), self.place().url());
            }
            Err(refused) if matches!(&**refused.code(), "losos::host" | "losos::login") => {}
            Err(refused) => return Err(refused),
        }
        let (sent, told) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut login = vec!["auth", "login", self.place().url()];
            if let Some(pin) = self.place().pin() {
                login.extend(["--fingerprint", pin]);
            }
            let shown = std::cell::Cell::new(false);
            let ended = self
                .each(&login, |event| {
                    if matches!(event, Event::Approve { .. }) {
                        shown.set(true);
                        let _ = sent.send(Ok(()));
                    }
                })
                .and_then(|events| self.signed_in(&events));
            match ended {
                Err(refused) if !shown.get() => {
                    let _ = sent.send(Err(refused));
                    return;
                }
                Err(refused) => {
                    self.desk()
                        .change(self.visit(), |view| view.set_problem(Some(refused)));
                }
                Ok(()) => {}
            }
            self.home();
        });
        told.recv()
            .unwrap_or_else(|_| Err(Failure::new("losos::glue", "losos ended early")))
    }

    /// Keep who signed in and give the window their session. A box that
    /// opens none asks at `LosOS` Login instead.
    fn signed_in(&self, events: &[Event]) -> Result<(), Failure> {
        let who = events.iter().find_map(|event| match event {
            Event::SignedIn { name, .. } => Some(name.clone()),
            _ => None,
        });
        let Some(who) = who else {
            return Err(Failure::new("losos::glue", "losos did not say who it is"));
        };
        self.hand_over()?;
        self.desk()
            .change(self.visit(), |view| view.set_name(Some(who)));
        Ok(())
    }

    /// The token from `losos auth token`, traded for the window's session.
    /// It stays on this side: no page ever sees it.
    fn hand_over(&self) -> Result<(), Failure> {
        let webview = |e: tauri::Error| Failure::new("losos::webview", e.to_string());
        let url = Work::parse(self.place().url())?;
        let host = url.host_str().unwrap_or_default().to_string();
        let held = self
            .window()
            .cookies_for_url(url.clone())
            .map_err(webview)?;
        if url.scheme() != "https" || held.iter().any(|c| c.name() == "losos_session") {
            return Ok(());
        }
        let events = self.drive(&["auth", "token", "--host", self.place().url()])?;
        let Some(token) = events.into_iter().find_map(|event| match event {
            Event::Token { token } => Some(token),
            _ => None,
        }) else {
            return Err(Failure::new("losos::glue", "losos gave no token"));
        };
        let pin = self.place().pin().as_deref();
        let Some(session) = Client::session(self.place().url(), pin, &token)? else {
            return Ok(());
        };
        let cookie = Cookie::build(("losos_session", session))
            .domain(host)
            .path("/")
            .secure(true)
            .http_only(true)
            .same_site(SameSite::Lax)
            .build();
        self.window().set_cookie(cookie).map_err(webview)
    }
}
