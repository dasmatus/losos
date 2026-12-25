//! Mutes and suspensions.

use alloc::format;
use alloc::string::{String, ToString};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::Limit;

/// A mute or a suspension.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hold {
    pub at: u64,
    pub by: String,
    /// When it ends by itself, in seconds since 1970; `None` until lifted.
    #[serde(default)]
    pub until: Option<u64>,
    #[serde(default)]
    pub reason: String,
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
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Holds {
    #[serde(default)]
    pub muted: Option<Hold>,
    #[serde(default)]
    pub suspended: Option<Hold>,
}

impl Holds {
    /// Whether nothing holds them.
    pub(super) fn is_empty(&self) -> bool {
        self.muted.is_none() && self.suspended.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::{Hold, Limit};
    use serde_json::json;

    #[test]
    fn a_hold_lasts_the_minutes_given_or_until_lifted() {
        let until = |doc| Hold::parse(&doc, "mo", 100).map(|hold| hold.until);
        assert_eq!(until(json!({ "minutes": 2 })), Ok(Some(220)));
        assert_eq!(until(json!({ "minutes": null })), Ok(None));
        assert_eq!(until(json!({})), Ok(None));
        for odd in [json!(0), json!(527_041), json!("2"), json!(-1)] {
            let said = until(json!({ "minutes": odd })).unwrap_err();
            assert_eq!(said, "minutes is 1 to 527040, or null until lifted");
        }
        let hold = Hold::parse(&json!({ "reason": "a\nb" }), "mo", 1).unwrap();
        assert_eq!(
            (hold.reason.as_str(), hold.words()),
            ("a b", "until lifted: a b".into())
        );
    }

    #[test]
    fn a_reason_is_one_short_line() {
        assert_eq!(Hold::clean_reason(" spam\nlinks "), "spam links");
        assert_eq!(
            Hold::clean_reason(&"x".repeat(900)).len(),
            Limit::Reason.value()
        );
    }
}
