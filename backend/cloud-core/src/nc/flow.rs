//! Login Flow v2: where the app opens the browser, where it polls, and
//! the app password it gets once.

use crate::util::Href;
use alloc::format;
use alloc::string::String;
use serde_json::{json, Value};

/// A sign-in at the box reached under `origin`.
#[derive(Debug, Clone, Copy)]
pub struct Flow<'a> {
    pub origin: &'a str,
}

impl Flow<'_> {
    /// The answer to a sign-in just started.
    #[must_use]
    pub fn started(&self, poll: &str, login: &str) -> Value {
        let origin = self.origin;
        json!({
            "poll": { "token": poll, "endpoint": format!("{origin}/index.php/login/v2/poll") },
            "login": format!("{origin}/index.php/login/v2/flow/{login}"),
        })
    }

    /// The answer to the poll that finds the sign-in allowed.
    #[must_use]
    pub fn granted(&self, login: &str, password: &str) -> Value {
        json!({
            "server": self.origin,
            "loginName": login,
            "appPassword": password,
        })
    }

    /// The poll's token, `token=<poll token>` in a form body.
    #[must_use]
    pub fn token(form: &str) -> String {
        form.split('&')
            .find_map(|part| part.strip_prefix("token="))
            .map_or_default(Href::decode_lossy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_poll_names_its_token_in_a_form() {
        assert_eq!(Flow::token("a=b&token=x%2By"), "x+y");
        assert_eq!(Flow::token("mytoken=x"), "");
    }

    #[test]
    fn addresses_are_on_the_origin_the_app_used() {
        let flow = Flow {
            origin: "https://box.local",
        };
        let started = flow.started("p", "l");
        assert_eq!(
            started["poll"]["endpoint"],
            "https://box.local/index.php/login/v2/poll"
        );
        assert_eq!(
            started["login"],
            "https://box.local/index.php/login/v2/flow/l"
        );
        let password = String::from_utf8(alloc::vec![b'p', b'w']).unwrap();
        assert_eq!(
            flow.granted("eva", &password)["server"],
            "https://box.local"
        );
    }
}
