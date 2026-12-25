//! A guest link as the box's edge makes it: read from the edge's answer,
//! and checked before the page hands it out.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::{String, ToString};

use serde_json::Value;

/// The link of one invite into one call.
#[derive(losos_fields::Fields)]
#[fields(get, new)]
pub struct GuestLink<'a> {
    call: &'a str,
    invite: &'a str,
}

impl GuestLink<'_> {
    /// The link in `said`: the edge's answer, then its HTTP status on a line
    /// of its own. `errors` is what the HTTP client complained of.
    /// # Errors
    /// When the edge made no link, or not this one.
    pub fn read(&self, said: &str, errors: &str) -> Result<String, String> {
        let (answer, status) = said.rsplit_once('\n').unwrap_or(("", said));
        if status.trim() != "200" {
            return Err(format!(
                "the edge answered {} {}{}",
                status.trim(),
                answer.trim(),
                errors.trim()
            ));
        }
        let url = serde_json::from_str::<Value>(answer)
            .map_err(|err| err.to_string())?
            .get("url")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or("the edge's answer has no url")?;
        self.check(&url)?;
        Ok(url)
    }

    /// A link is `https://<host>/calls/guest/?call=<call>&invite=<invite>`:
    /// whatever the edge says, the page gets nothing else to hand out.
    /// # Errors
    /// What is wrong with `url`.
    pub fn check(&self, url: &str) -> Result<(), String> {
        let rest = url.strip_prefix("https://").ok_or("not an https link")?;
        let (host, tail) = rest.split_once('/').ok_or("no path")?;
        let host_ok = !host.is_empty()
            && host
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b".-:[]".contains(&byte));
        let (call, invite) = (self.call, self.invite);
        if !host_ok || tail != format!("calls/guest/?call={call}&invite={invite}") {
            return Err(format!("an unexpected link: {url}"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
