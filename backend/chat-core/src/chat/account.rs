//! Making a person's account, and ending what they hold.

use alloc::format;
use alloc::string::String;

use serde_json::{json, Value};

use super::{ChatError, Encoded as _, Named, Service};

/// An account the homeserver has.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Account {
    user_id: String,
    /// The status the homeserver refused its display name with, if it did.
    name_refused: Option<u16>,
}

impl Service<'_> {
    /// Make the account of `who` if it is not there yet, and give it the
    /// display name LosOS Login has.
    ///
    /// # Errors
    /// When the homeserver cannot be asked or refuses the account.
    pub fn account(&self, who: Named<'_>) -> Result<Account, ChatError> {
        let user_id = self.user_id(who.name());
        let made = self.call(
            "POST",
            "/_matrix/client/v3/register",
            Some(&json!({
                "type": "m.login.application_service",
                "username": who.name(),
                "inhibit_login": true,
            })),
        )?;
        let there = made.status() == 400 && made.text("errcode") == Some("M_USER_IN_USE");
        if made.status() != 200 && !there {
            return Err(made.refusal());
        }
        let name_refused = self.keep_display_name(&user_id, who.shown())?;
        Ok(Account {
            user_id,
            name_refused,
        })
    }

    /// Set the display name only when it differs: each change is an event
    /// in every room.
    fn keep_display_name(&self, user_id: &str, wanted: &str) -> Result<Option<u16>, ChatError> {
        let profile = format!(
            "/_matrix/client/v3/profile/{}/displayname",
            user_id.encoded()
        );
        let now = self.call_as(user_id, "GET", &profile, None)?;
        if now.text("displayname") == Some(wanted) {
            return Ok(None);
        }
        let name = json!({ "displayname": wanted });
        let set = self.call_as(user_id, "PUT", &profile, Some(&name))?;
        Ok(Some(set.status()).filter(|status| *status != 200))
    }

    /// Sign every device of `name` out, the one signed in here for that too,
    /// and say whether there was an account to do it for.
    ///
    /// # Errors
    /// When the homeserver cannot be asked or refuses the sign-out.
    pub fn sign_out_everywhere(&self, name: &str) -> Result<bool, ChatError> {
        let login = self.call(
            "POST",
            "/_matrix/client/v3/login",
            Some(&Self::login(name, "LosOS sign-out")),
        )?;
        let Ok(theirs) = login.granted("access_token") else {
            return Ok(false);
        };
        let all = "/_matrix/client/v3/logout/all";
        let out = self
            .homeserver()
            .call("POST", all, &theirs, Some(&json!({})))?;
        out.accepted().map(|_| true)
    }

    /// The body that signs a device in for `name`.
    pub(super) fn login(name: &str, device_name: &str) -> Value {
        json!({
            "type": "m.login.application_service",
            "identifier": { "type": "m.id.user", "user": name },
            "initial_device_display_name": device_name,
        })
    }
}
