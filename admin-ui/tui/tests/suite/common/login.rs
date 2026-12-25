//! `LosOS` Login as the mock box plays it: device codes, refreshes, the
//! token exchange and revocation, for the companion and the terminal.

use std::collections::HashMap;

use serde_json::{json, Value};

/// What the box's `LosOS` Login knows of the companion.
#[derive(Default, losos_fields::Fields)]
#[fields(
    get(polls, access, clients, refresh, refreshes, revoked, shown),
    set(deny, refresh, exchanges),
    edit(shown)
)]
pub(crate) struct Login {
    /// The browser says no instead of approving.
    deny: bool,
    /// How often the companion's token endpoint was asked for the device code.
    polls: u32,
    /// The same, for the terminal's own client.
    tui_polls: u32,
    /// Live access tokens.
    access: Vec<String>,
    /// Which client each access token was issued to.
    clients: HashMap<String, String>,
    /// The one refresh token that still counts.
    refresh: Option<String>,
    refreshes: u32,
    /// Tokens handed back at the revocation endpoint.
    revoked: Vec<String>,
    /// Every Bearer token the box was shown, live or not.
    shown: Vec<String>,
    /// The terminal's token gets the companion one; an older box refuses.
    exchanges: bool,
    issued: u32,
}

impl Login {
    fn issue(&mut self, client: &str) -> Value {
        self.issued += 1;
        let access = format!("authelia_at_{}.sig", self.issued);
        let refresh = format!("authelia_rt_{}.sig", self.issued);
        self.access.push(access.clone());
        self.clients.insert(access.clone(), client.to_string());
        self.refresh = Some(refresh.clone());
        json!({ "access_token": access, "refresh_token": refresh,
            "expires_in": 3599, "token_type": "bearer", "scope": "openid profile offline_access" })
    }

    /// The box stops taking every access token it handed out, as an hour
    /// going by does.
    pub(crate) fn expire(&mut self) {
        self.access.clear();
    }

    /// The token endpoint, the device authorization and the revocation.
    pub(super) fn answer(
        &mut self,
        url: &str,
        path: &str,
        form: &HashMap<String, String>,
    ) -> (u16, Value) {
        let oauth = |error: &str| (400, json!({ "error": error }));
        let client = form.get("client_id").map(String::as_str);
        if !matches!(
            client,
            Some(losos_access::COMPANION_CLIENT_ID | losos_access::TUI_CLIENT_ID)
        ) {
            return (401, json!({ "error": "invalid_client" }));
        }
        let client = client.unwrap_or("");
        match path {
            "/auth/api/oidc/device-authorization" => {
                let page = format!("{url}/auth/consent/openid/device-authorization");
                (
                    200,
                    json!({ "device_code": "authelia_dc_1", "user_code": "WDJBMJHT",
                    "verification_uri": page,
                    "verification_uri_complete": format!("{page}?user_code=WDJBMJHT"),
                    "expires_in": 600, "interval": 0 }),
                )
            }
            "/auth/api/oidc/token" => match form.get("grant_type").map(String::as_str) {
                Some("urn:ietf:params:oauth:grant-type:device_code") => {
                    let count = if client == losos_access::TUI_CLIENT_ID {
                        self.tui_polls += 1;
                        self.tui_polls
                    } else {
                        self.polls += 1;
                        self.polls
                    };
                    if form.get("device_code").map(String::as_str) != Some("authelia_dc_1") {
                        oauth("invalid_grant")
                    } else if count == 1 {
                        oauth("authorization_pending")
                    } else if self.deny {
                        oauth("access_denied")
                    } else {
                        (200, self.issue(client))
                    }
                }
                Some("refresh_token") => {
                    // A refresh token counts once; showing an old one ends
                    // the whole sign-in, as LosOS Login does.
                    if form.get("refresh_token") == self.refresh.as_ref() {
                        self.refreshes += 1;
                        // The access token it replaces stops counting too.
                        self.access.clear();
                        (200, self.issue(client))
                    } else {
                        self.access.clear();
                        self.refresh = None;
                        oauth("invalid_grant")
                    }
                }
                Some("urn:ietf:params:oauth:grant-type:token-exchange") if self.exchanges => {
                    let from = form.get("subject_token").and_then(|t| self.clients.get(t));
                    if from.is_some_and(|c| c == losos_access::TUI_CLIENT_ID) {
                        (200, self.issue(client))
                    } else {
                        oauth("invalid_grant")
                    }
                }
                _ => oauth("unsupported_grant_type"),
            },
            "/auth/api/oidc/revocation" => {
                let token = form.get("token").cloned().unwrap_or_default();
                self.access.retain(|t| *t != token);
                if self.refresh.as_ref() == Some(&token) {
                    self.refresh = None;
                }
                self.revoked.push(token);
                (200, json!({}))
            }
            _ => (404, json!({ "error": "not here" })),
        }
    }
}
