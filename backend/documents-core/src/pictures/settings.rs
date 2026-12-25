//! One person's picture settings and what may be done to them.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::{Age, Blur, By, Change, Limit, Mark, Refused, Sender};

/// One person's settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(trusted), copy(age), with(blur))]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default)]
    blur: Blur,
    /// Chat IDs and mail addresses, folded to lower case.
    #[serde(default)]
    trusted: Vec<String>,
    /// The person's own choice; a child has it on whatever this says.
    #[serde(default)]
    nudity_check: bool,
    /// The private-details warning, on until the person turns it off; a
    /// child has it on whatever this says.
    #[serde(default = "Settings::on")]
    details_check: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    age: Option<Mark>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            blur: Blur::default(),
            trusted: Vec::new(),
            nudity_check: false,
            details_check: Settings::on(),
            age: None,
        }
    }
}

impl Settings {
    fn on() -> bool {
        true
    }

    #[must_use]
    pub fn is_child(&self) -> bool {
        self.age.is_some_and(|mark| mark.age() == Age::Child)
    }

    #[must_use]
    pub fn is_adult(&self) -> bool {
        self.age.is_some_and(|mark| mark.age() == Age::Adult)
    }

    /// The blur in force: a child's `nobody` (set before the mark) counts as
    /// `everyone`.
    #[must_use]
    pub fn blur(&self) -> Blur {
        if self.blur == Blur::Nobody && !self.is_adult() {
            Blur::Everyone
        } else {
            self.blur
        }
    }

    /// Whether the nudity warning is on.
    #[must_use]
    pub fn nudity_check(&self) -> bool {
        self.nudity_check || self.is_child()
    }

    /// Whether the private-details warning is on.
    #[must_use]
    pub fn details_check(&self) -> bool {
        self.details_check || self.is_child()
    }

    #[must_use]
    pub fn trusts(&self, id: &str) -> bool {
        self.trusted.contains(&Sender::fold(id))
    }

    /// What the page is told.
    #[must_use]
    pub fn render(&self) -> Value {
        json!({
            "blur": self.blur(),
            "trusted": self.trusted,
            "nudityCheck": self.nudity_check(),
            "detailsCheck": self.details_check(),
            "age": self.age,
            "child": self.is_child(),
            "mayShowAll": self.is_adult(),
        })
    }

    /// Why a sender's pictures show at once, or `None` when they arrive
    /// blurred. `known` says whether the sender is on this box or in the
    /// person's contacts; it is asked only when the answer depends on it.
    pub fn shown_because(
        &self,
        sender: &str,
        known: impl FnOnce() -> bool,
    ) -> Option<&'static str> {
        if self.trusts(sender) {
            return Some("trusted");
        }
        match self.blur() {
            Blur::Nobody => Some("setting"),
            Blur::Strangers if known() => Some("known"),
            Blur::Strangers | Blur::Everyone => None,
        }
    }

    /// The person's own change.
    /// # Errors
    /// When the age mark does not allow it; nothing is changed then.
    pub fn apply(&mut self, change: &Change) -> Result<(), Refused> {
        let shows_all = change.blur() == Some(Blur::Nobody);
        let quiet = change.nudity_check() == Some(false) || change.details_check() == Some(false);
        if self.is_child() && (quiet || shows_all) {
            return Err(Refused::Child);
        }
        if shows_all && !self.is_adult() {
            return Err(Refused::NotAdult);
        }
        if let Some(blur) = change.blur() {
            self.blur = blur;
        }
        if let Some(on) = change.nudity_check() {
            self.nudity_check = on;
        }
        if let Some(on) = change.details_check() {
            self.details_check = on;
        }
        Ok(())
    }

    /// Trust `id`, an ID [`Sender::checked`] returned, or stop trusting it.
    /// # Errors
    /// The sentence saying the list is full; nothing is changed then.
    pub fn trust(&mut self, id: String, trusted: bool) -> Result<(), String> {
        let most = Limit::Trusted.size();
        let others = self.trusted.iter().filter(|known| **known != id).count();
        if trusted && others >= most {
            return Err(format!("at most {most} people can be trusted"));
        }
        self.trusted.retain(|known| *known != id);
        if trusted {
            self.trusted.push(id);
            self.trusted.sort();
        }
        Ok(())
    }

    /// An administrator's mark: adult, child, or none.
    pub fn mark(&mut self, age: Option<Age>, now: u64) {
        self.age = age.map(|age| Mark::build().age(age).by(By::Admin).since(now).done());
    }

    /// A purchase on Binance finished. Says whether it made the person an
    /// adult: an administrator's child mark stands, and so does a mark that
    /// already says adult.
    pub(super) fn bought(&mut self, now: u64) -> bool {
        let held = self
            .age
            .is_some_and(|mark| mark.age() == Age::Child && mark.by() == By::Admin);
        if held || self.is_adult() {
            return false;
        }
        self.age = Some(
            Mark::build()
                .age(Age::Adult)
                .by(By::Binance)
                .since(now)
                .done(),
        );
        true
    }
}
