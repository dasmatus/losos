//! Mutes and suspensions.

use alloc::format;
use alloc::string::{String, ToString};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::Limit;

/// A mute or a suspension.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(at, by), build)]
#[serde(rename_all = "camelCase")]
pub struct Hold {
    at: u64,
    by: String,
    /// When it ends by itself, in seconds since 1970; `None` until lifted.
    #[serde(default)]
    until: Option<u64>,
    #[serde(default)]
    reason: String,
}

impl Hold {
    /// A hold by `by` from a request's `minutes` (absent or null: until
    /// lifted) and `reason`.
    ///
    /// # Errors
    /// When the minutes are not a number, or more than a year.
    pub fn parse(doc: &Value, by: &str, now: u64) -> Result<Hold, String> {
        let most = Limit::HoldMinutes.value() as u64;
        let until = match doc.get("minutes") {
            None | Some(Value::Null) => None,
            Some(minutes) => {
                let minutes = minutes.as_u64().filter(|given| (1..=most).contains(given));
                let minutes = minutes
                    .ok_or_else(|| format!("minutes is 1 to {most}, or null until lifted"))?;
                Some(now + minutes * 60)
            }
        };
        let reason = doc.get("reason").and_then(Value::as_str).unwrap_or("");
        Ok(Hold {
            at: now,
            by: by.to_string(),
            until,
            reason: Self::clean_reason(reason),
        })
    }

    /// Whether it still holds at `now`.
    #[must_use]
    pub fn live(&self, now: u64) -> bool {
        self.until.is_none_or(|end| end > now)
    }

    /// What the log says of it: how long, and why when a reason was given.
    #[must_use]
    pub fn words(&self) -> String {
        let until = match self.until {
            Some(end) => format!("until {end}"),
            None => "until lifted".to_string(),
        };
        if self.reason.is_empty() {
            until
        } else {
            format!("{until}: {}", self.reason)
        }
    }

    /// A moderator's reason, one line and not too long.
    #[must_use]
    pub fn clean_reason(reason: &str) -> String {
        reason
            .chars()
            .map(|letter| if letter.is_control() { ' ' } else { letter })
            .take(Limit::Reason.value())
            .collect::<String>()
            .trim()
            .to_string()
    }
}

/// What holds one person.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, set, take)]
pub struct Holds {
    #[serde(default)]
    muted: Option<Hold>,
    #[serde(default)]
    suspended: Option<Hold>,
}

impl Holds {
    /// Whether nothing holds them.
    pub(super) fn is_empty(&self) -> bool {
        self.muted.is_none() && self.suspended.is_none()
    }
}

#[cfg(test)]
mod tests;
