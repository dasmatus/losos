//! What lososd says about the person, or that it does not answer.

use alloc::vec::Vec;

use losos_page::i18n::Messages;
use losos_page::nav::Me;
use losos_page::pin_links::PinLinks;
use losos_page::shell::NavEntry;
use serde_json::Value;

use crate::answer::Answer;
use crate::caller::Caller;

/// lososd's word on the person asking.
pub struct Asked {
    up: bool,
    me: Me,
    pins: Option<Vec<NavEntry>>,
}

impl Asked {
    /// lososd's answers to `/api/me` and, when that was one, `/api/pins`.
    /// Whom it does not know is taken as nginx names them.
    #[must_use]
    pub fn read(caller: &Caller, me: &Answer, pins: Option<&Answer>, messages: &Messages) -> Self {
        let mut asked = Self {
            up: *me != Answer::Down,
            me: caller.me(),
            pins: None,
        };
        let Answer::Json(said) = me else {
            return asked;
        };
        let known = Me::from_json(said);
        if known.name().is_none() && !known.spare_key() {
            return asked;
        }
        asked.me = known;
        if let (Some(Answer::Json(pins)), false) = (pins, Self::held(said)) {
            asked.pins = Some(PinLinks::new(messages).of(pins));
        }
        asked
    }

    /// Whether a rule of LosOS Login holds the person to their account.
    fn held(said: &Value) -> bool {
        said["locked"]
            .as_array()
            .is_some_and(|rules| !rules.is_empty())
    }

    /// Whether lososd answered at all.
    #[must_use]
    pub fn up(&self) -> bool {
        self.up
    }

    #[must_use]
    pub fn me(&self) -> &Me {
        &self.me
    }

    #[must_use]
    pub fn pins(&self) -> Option<&[NavEntry]> {
        self.pins.as_deref()
    }
}

#[cfg(test)]
mod tests;
