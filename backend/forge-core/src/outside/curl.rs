//! curl's arguments for one question, and what its output says.

use super::{Answer, Ask, Limit};
use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// One run of curl.
pub struct Curl;

impl Curl {
    /// What stands before the status curl writes after the body.
    const fn mark() -> &'static str {
        "\n<<losos-outside>>"
    }

    /// Everything curl is told for `ask`: http and https only, redirects
    /// too, and within the limits. No cookie and no referrer goes along.
    #[must_use]
    pub fn arguments(ask: &Ask) -> Vec<String> {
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
            "LosOS Repos",
            "--write-out",
            &format!("{}%{{http_code}}", Self::mark()),
        ]
        .into_iter()
        .map(ToOwned::to_owned)
        .collect();
        let Ask::Picture { url } = ask;
        out.push("--header".to_owned());
        out.push("Accept: image/avif, image/webp, image/png, image/*;q=0.8".to_owned());
        out.push("--".to_owned());
        out.push(url.clone());
        out
    }

    /// The answer in what curl wrote and how it ended.
    #[must_use]
    pub fn answer(code: i32, stdout: &[u8], stderr: &str) -> Answer {
        if code != 0 {
            let line = stderr.lines().last().unwrap_or("").trim();
            let why: String = line.chars().take(200).collect();
            return Answer::failed(format!("curl ended with {code}: {why}"));
        }
        let mark = Self::mark().as_bytes();
        let at = stdout.windows(mark.len()).rposition(|part| part == mark);
        let Some(at) = at else {
            return Answer::failed("curl said nothing of how it went".into());
        };
        let status = core::str::from_utf8(&stdout[at + mark.len()..]).ok();
        Answer::of(
            status
                .and_then(|text| text.trim().parse().ok())
                .unwrap_or(0),
            stdout[..at].to_vec(),
        )
    }
}

#[cfg(test)]
mod tests;
