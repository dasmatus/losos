//! Signing in while the password is still in hand.

use super::Setup;
use crate::host::{Direct, Host};
use crate::{signin, web};
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde_json::Value;

/// LosOS Login starts once the claim wrote its people file.
enum Patience {
    PauseMs = 1_500,
    Tries = 10,
}

impl Setup<'_> {
    /// Sign in to LosOS Login with the password in hand, so the last step
    /// need not ask for it. No cookies when it is not up in time, and the
    /// last step then asks.
    pub(super) fn join(
        &self,
        host: &mut dyn Host,
        key: Option<&str>,
        login: &str,
        password: &str,
    ) -> Vec<String> {
        let me = Direct {
            method: "GET",
            path: "/api/me",
            key,
            ..Direct::default()
        };
        let alone = |me: &Value| me["standalone"] == false;
        if self.http() || host.direct(&me).value().as_ref().is_some_and(alone) {
            return Vec::new();
        }
        let from = web::forwarded(self.req);
        for _ in 0..Patience::Tries as u32 {
            if signin::login_up(host, &from) {
                let form = [("username", login), ("password", password)]
                    .map(|(name, value)| (name.to_string(), value.to_string()));
                return match signin::password(host, &from, &self.messages, &form) {
                    signin::Outcome::Go(resp) => resp
                        .headers
                        .into_iter()
                        .filter(|(name, _)| name == "set-cookie")
                        .map(|(_, cookie)| cookie)
                        .collect(),
                    _ => Vec::new(),
                };
            }
            host.pause(Patience::PauseMs as u32);
        }
        Vec::new()
    }
}
