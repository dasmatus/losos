//! The first-run claim: who gets to own the box.

use crate::http::identity::Identity;
use crate::http::reply::Reply;
use crate::http::Api;
use crate::io_backend::IoLosos;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_admission_core::origin::ClaimOrigin;
use std::future::ready;

/// The first-run claim: who gets to own the box.
pub(in crate::http) struct Claim;

impl Claim {
    /// `GET /api/setup/claim`: has this box got an owner yet? No token required.
    ///
    /// The page has to ask this before it can decide whether to show the wizard or
    /// the sign-in dialog, and on an unclaimed box there is no token to ask with.
    // `people` says whether anyone can sign in as an administrator yet. A box
    // claimed before sign-in went through LosOS Login has nobody, and its owner
    // makes the first account with the spare key ([`Self::post_claim`]).
    pub(in crate::http) async fn get_claim_state(api: web::Data<Api>) -> HttpResponse {
        let people = api.people.has_admin().unwrap_or(false);
        ready(Reply::run(&api, move |l| {
            let mut v = crate::losos::cmd_claim_state(l)?;
            v["people"] = serde_json::Value::Bool(people);
            Ok(v)
        }))
        .await
    }

    /// `POST /api/setup/claim`: set the first password and take ownership.
    // Unauthenticated **while the box is unclaimed, and never after**. See
    // [`crate::losos::cmd_claim`] for why this window exists at all: the admin
    // token is minted into a 0600 file on a box with no shell, so without it a
    // fresh appliance cannot be administered by anyone.
    //
    // The token is handed back in the reply so the page can continue
    // authenticated. That is the same secret the gate checks, released exactly
    // once, to the caller who just proved they were on the LAN during the window
    // and set the owner password. After that this route refuses every call, so
    // the token cannot be re-fetched by a later visitor.
    pub(in crate::http) async fn post_claim(
        api: web::Data<Api>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let shape =
            r#"body must be JSON: {"name": "...", "password": "...", "user": "..." (optional)}"#;
        let header = |name: &str| req.headers().get(name).and_then(|v| v.to_str().ok());
        let hostname = std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap_or_default();
        if let Some(why) = ClaimOrigin::claim_fault(
            header("content-type"),
            header("host"),
            header("origin"),
            hostname.trim(),
        ) {
            tracing::warn!(reason = why, "refused a claim request");
            return Reply::err(StatusCode::FORBIDDEN, why);
        }
        let Ok(doc) = serde_json::from_slice::<serde_json::Value>(&body) else {
            return Reply::err(StatusCode::BAD_REQUEST, shape);
        };
        let user = match doc.get("user") {
            None | Some(serde_json::Value::Null) => crate::setup::DEFAULT_ADMIN_USER.to_string(),
            Some(serde_json::Value::String(u)) => u.clone(),
            Some(_) => return Reply::err(StatusCode::BAD_REQUEST, shape),
        };
        let Some(password) = doc.get("password").and_then(|p| p.as_str()) else {
            return Reply::err(StatusCode::BAD_REQUEST, shape);
        };
        // The first person's sign-in name. Checked before anything runs, so a
        // bad one costs nothing.
        let name = match doc.get("name") {
            None | Some(serde_json::Value::Null) => "admin".to_string(),
            Some(serde_json::Value::String(n)) => n.trim().to_string(),
            Some(_) => return Reply::err(StatusCode::BAD_REQUEST, shape),
        };
        if let Err(e) = crate::people::validate_name(&name) {
            return Reply::err(StatusCode::BAD_REQUEST, &e);
        }
        if let Err(e) = crate::setup::validate_password(password) {
            return Reply::err(StatusCode::BAD_REQUEST, &e);
        }
        let email = api.mail_domain.address(&name);
        // A box claimed before people signed in through LosOS Login: the spare key
        // makes the first account, once.
        if Identity::authorized(&api, &req) {
            return match api.people.has_admin() {
                Ok(true) => Reply::err(
                    StatusCode::CONFLICT,
                    "this box already has an administrator",
                ),
                Ok(false) => {
                    let secret = crate::setup::validate_password(password).expect("checked above");
                    let people = api.clone();
                    Reply::run(&api, move |l| {
                        people.people.add(
                            &name,
                            &name,
                            &email,
                            &secret,
                            &[crate::people::ADMINS, crate::people::OWNER],
                        )?;
                        Self::remember_owner(l, &name)?;
                        Ok(serde_json::json!({ "name": name }))
                    })
                }
                Err(e) => Reply::error_response(&e),
            };
        }
        let token = api.token.clone();
        let claims = api.clone();
        ready(Reply::run(&api, move |l| {
            // Held across the claim on purpose: two claims racing each other
            // would otherwise both see an unclaimed box.
            let mut receipts = claims
                .claims
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let mut out = crate::losos::cmd_claim(l, &user, password, &token, &mut receipts)?;
            if out.get("replayed").is_none() {
                // The first person on a box is its administrator. The password
                // is the one LosOS Cloud just took, so one password opens both.
                let secret =
                    crate::setup::validate_password(password).map_err(|e| anyhow::anyhow!(e))?;
                claims.people.add(
                    &name,
                    &name,
                    &email,
                    &secret,
                    &[crate::people::ADMINS, crate::people::OWNER],
                )?;
                Self::remember_owner(l, &name)?;
            }
            out["name"] = serde_json::Value::String(name);
            Ok(out)
        }))
        .await
    }

    /// Record which person owns the box's LosOS Cloud account, so their
    /// password changes change that one too.
    fn remember_owner(losos: &mut IoLosos, name: &str) -> anyhow::Result<()> {
        use crate::losos::Losos;
        let mut state = losos.load_state()?;
        state.set_owner(Some(name.to_string()));
        losos.save_state(&state)
    }
}
