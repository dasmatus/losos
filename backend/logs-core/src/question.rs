//! One HTTP/1.0 request to lososd over loopback.

use alloc::{format, string::String};
use core::fmt::Write as _;
use core::time::Duration;

/// The request's text.
pub struct Question;

impl Question {
    /// How long each step may take. The answer that matters most is "lososd
    /// does not answer", and the page must not wait long for it.
    #[must_use]
    pub const fn step_within() -> Duration {
        Duration::from_secs(3)
    }

    /// `GET path` with `headers`. A header with no value is left out.
    #[must_use]
    pub fn get(path: &str, headers: &[(&str, String)]) -> String {
        let mut request =
            format!("GET {path} HTTP/1.0\r\nHost: 127.0.0.1\r\nAccept: application/json\r\n");
        for (name, value) in headers {
            // A value nginx passed on, never a way to add a header.
            let value: String = value.chars().filter(|ch| !ch.is_control()).collect();
            if !value.is_empty() {
                let _ = write!(request, "{name}: {value}\r\n");
            }
        }
        request.push_str("\r\n");
        request
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_header_adds_no_other_and_an_empty_one_is_left_out() {
        let request = Question::get(
            "/api/me",
            &[
                ("Remote-User", "matus\r\nX-Losos-As: root".into()),
                ("Remote-Groups", "\r\n".into()),
            ],
        );
        assert_eq!(
            request,
            "GET /api/me HTTP/1.0\r\nHost: 127.0.0.1\r\nAccept: application/json\r\n\
             Remote-User: matusX-Losos-As: root\r\n\r\n"
        );
    }
}
