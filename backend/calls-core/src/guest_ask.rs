//! What the box says to its edge to get a guest link. curl carries it: the
//! token goes in the body on curl's stdin, never on a command line.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::time::Duration;

use crate::guest_link::GuestLink;

/// One question for a link, from the box the edge knows as `id`.
pub struct GuestAsk<'a> {
    /// The registrar's URL, `https://register.<edge>`.
    pub registrar: &'a str,
    pub id: &'a str,
    pub token: &'a str,
    pub link: &'a GuestLink<'a>,
}

impl GuestAsk<'_> {
    /// curl's own limit is 15 s; past this it is killed.
    #[must_use]
    pub const fn within() -> Duration {
        Duration::from_secs(20)
    }

    /// curl's command line. It prints the answer and then the status on a
    /// line of its own, which [`GuestLink::read`] takes.
    #[must_use]
    pub fn curl_args(&self) -> Vec<String> {
        let url = format!("{}/calls/guest-link", self.registrar.trim_end_matches('/'));
        [
            "-sS",
            "--max-time",
            "15",
            "-w",
            "\n%{http_code}",
            "-H",
            "Content-Type: application/json",
            "--data-binary",
            "@-",
        ]
        .into_iter()
        .map(String::from)
        .chain([url])
        .collect()
    }

    /// What goes on curl's stdin.
    #[must_use]
    pub fn body(&self) -> String {
        serde_json::json!({
            "appliance_id": self.id,
            "token": self.token.trim(),
            "call": self.link.call,
            "invite": self.link.invite,
        })
        .to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_token_is_in_the_body_and_not_on_the_command_line() {
        let ask = GuestAsk {
            registrar: "https://register.example/",
            id: "mattbox",
            token: "secret-token\n",
            link: &GuestLink {
                call: "c",
                invite: "i",
            },
        };
        let body = r#"{"appliance_id":"mattbox","token":"secret-token","call":"c","invite":"i"}"#;
        assert_eq!(ask.body(), body);
        let args = ask.curl_args();
        assert!(args.iter().all(|arg| !arg.contains("secret-token")));
        let last = args.last().map(String::as_str);
        assert_eq!(last, Some("https://register.example/calls/guest-link"));
    }
}
