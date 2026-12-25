//! curl's arguments for one feed, and what its output says.

use super::{Answer, Limit, Request};
use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// One run of curl.
pub struct Curl;

impl Curl {
    /// What stands before the line curl writes after the body.
    const fn mark() -> &'static str {
        "\n<<losos-webcal>>"
    }

    /// Everything curl is told to read `address`: http and https only,
    /// redirects too, within the limits, and the validators of the last
    /// read when they are safe to put in a header.
    #[must_use]
    pub fn arguments(request: &Request, address: &str) -> Vec<String> {
        let mut out: Vec<String> = [
            "--silent",
            "--show-error",
            "--proto",
            "=http,https",
            "--proto-redir",
            "=http,https",
            "--location",
            "--max-redirs",
            "5",
            "--compressed",
            "--connect-timeout",
            "10",
            "--max-time",
            &Limit::Seconds.value().to_string(),
            "--max-filesize",
            &Limit::Bytes.value().to_string(),
            "--user-agent",
            "LosOS Calendar",
            "--header",
            "Accept: text/calendar, text/plain;q=0.5, */*;q=0.1",
            "--write-out",
            &format!(
                "{}%{{http_code}}\t%header{{etag}}\t%header{{last-modified}}",
                Self::mark()
            ),
        ]
        .into_iter()
        .map(ToOwned::to_owned)
        .collect();
        for (header, value) in [
            ("If-None-Match", &request.etag),
            ("If-Modified-Since", &request.last_modified),
        ] {
            if !value.is_empty() && !value.contains(['\r', '\n']) {
                out.push("--header".to_owned());
                out.push(format!("{header}: {value}"));
            }
        }
        out.push("--".to_owned());
        out.push(address.to_owned());
        out
    }

    /// The answer in what curl wrote and how it ended.
    #[must_use]
    pub fn answer(code: i32, stdout: &[u8], stderr: &str) -> Answer {
        let mark = Self::mark().as_bytes();
        let at = stdout
            .windows(mark.len())
            .rposition(|window| window == mark);
        let (body, tail) = match at {
            Some(start) => (
                &stdout[..start],
                String::from_utf8_lossy(&stdout[start + mark.len()..]),
            ),
            None => (&stdout[..0], "".into()),
        };
        let mut parts = tail.split('\t');
        let mut part = |longest: usize| -> String {
            let text = parts.next().unwrap_or("").trim();
            text.chars().take(longest).collect()
        };
        let status = part(usize::MAX).parse().unwrap_or(0);
        let etag = part(200);
        let last_modified = part(100);
        let ended_well = code == 0;
        Answer {
            status,
            etag,
            last_modified,
            error: if ended_well {
                String::new()
            } else {
                Self::error(code, stderr)
            },
            body: if ended_well {
                body.to_vec()
            } else {
                Vec::new()
            },
        }
    }

    /// Whether the next address is worth a try: only "nothing answered"
    /// moves on to plain http.
    #[must_use]
    pub fn may_try_next(code: i32) -> bool {
        code == 7
    }

    /// curl's failure in words.
    fn error(code: i32, stderr: &str) -> String {
        // The box's address filter (the box, its link, private networks)
        // drops the packets: a datagram's send fails at once, a TCP connect
        // retries until --connect-timeout and lands on 28 below.
        if stderr.contains("Permission denied") || stderr.contains("not permitted") {
            return "the box does not read calendars from that address".into();
        }
        match code {
            6 => "the server's name was not found".into(),
            7 => "nothing answered at that address".into(),
            28 => "the server took too long to answer".into(),
            35 | 60 => "the server's certificate could not be checked".into(),
            47 => "the address redirects too many times".into(),
            63 => "the calendar is larger than 10 MB".into(),
            1 => "that kind of address cannot be read".into(),
            _ => {
                let line = stderr.lines().last().unwrap_or("").trim();
                let line = line.strip_prefix("curl: ").unwrap_or(line);
                let line = line.split_once(") ").map_or(line, |(_, rest)| rest);
                if line.is_empty() {
                    format!("the calendar could not be read (curl {code})")
                } else {
                    line.chars().take(200).collect()
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_read_comes_back_with_its_status_and_validators() {
        let out = b"BEGIN:VCALENDAR\n<<losos-webcal>>200\t\"v1\"\tWed, 21 Oct 2026 07:28:00 GMT";
        let answer = Curl::answer(0, out, "");
        assert_eq!(answer.status, 200);
        assert_eq!(answer.etag, "\"v1\"");
        assert_eq!(answer.last_modified, "Wed, 21 Oct 2026 07:28:00 GMT");
        assert_eq!(answer.body, b"BEGIN:VCALENDAR");
        assert_eq!(answer.error, "");
    }

    #[test]
    fn a_failure_is_said_in_words_and_has_no_body() {
        let answer = Curl::answer(6, b"half\n<<losos-webcal>>000\t\t", "curl: (6) x");
        assert_eq!(answer.error, "the server's name was not found");
        assert_eq!(answer.body, [] as [u8; 0]);
        assert_eq!(
            Curl::answer(56, b"", "curl: (56) Recv failure").error,
            "Recv failure"
        );
        assert_eq!(
            Curl::answer(56, b"", "").error,
            "the calendar could not be read (curl 56)"
        );
        assert!(Curl::may_try_next(7));
        assert!(!Curl::may_try_next(28));
    }

    #[test]
    fn a_validator_with_a_line_break_is_left_out() {
        let request = Request {
            etag: "a\r\nX: y".into(),
            last_modified: "Wed".into(),
            ..Request::default()
        };
        let arguments = Curl::arguments(&request, "https://f.example/");
        assert!(!arguments.iter().any(|one| one.starts_with("If-None")));
        assert_eq!(
            arguments[arguments.len() - 4..],
            [
                "--header",
                "If-Modified-Since: Wed",
                "--",
                "https://f.example/"
            ]
        );
    }
}
