//! Sign-ins through a box: the gateway sends the person to a box that an
//! admin linked, whose LosOS Login has their passkey, and the box sends them
//! back with an approval for the ask. In memory only.

use alloc::collections::BTreeMap;
use alloc::string::String;

use losos_people_core::random::Random;
use losos_sign_in_core::token::Token;

use crate::refusal::Refusal;

/// What a box is asked to confirm someone for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Purpose {
    /// Signing in to the gateway.
    SignIn,
    /// Linking this admin, signed in already, to their account on the box.
    Link(String),
}

/// One ask under way.
#[derive(Debug)]
struct Ask {
    purpose: Purpose,
    home: String,
    until: u64,
}

/// The asks' own numbers.
enum Limit {
    /// Seconds a person has to confirm.
    Wait = 600,
    /// Asks kept at most.
    Kept = 256,
}

/// Every ask under way, by the digest of its token.
#[derive(Debug, Default)]
pub struct Asks {
    asks: BTreeMap<String, Ask>,
}

impl Asks {
    /// Begin to ask the box `home`; the token goes along with the person.
    ///
    /// # Errors
    /// There are no random bytes.
    pub fn begin(
        &mut self,
        purpose: Purpose,
        home: String,
        now: u64,
        random: &impl Random,
    ) -> Result<Token, Refusal> {
        let token = Token::fresh(random).map_err(|_| Refusal::NoRandom)?;
        self.asks.retain(|_, ask| ask.until > now);
        if self.asks.len() >= Limit::Kept as usize {
            let oldest = self.asks.iter().min_by_key(|(_, ask)| ask.until);
            if let Some(key) = oldest.map(|(key, _)| key.clone()) {
                self.asks.remove(&key);
            }
        }
        let until = now + Limit::Wait as u64;
        let ask = Ask {
            purpose,
            home,
            until,
        };
        self.asks.insert(token.digest(), ask);
        Ok(token)
    }

    /// What `token` asked for, and of which box. It works once.
    pub fn take(&mut self, token: &Token, now: u64) -> Option<(Purpose, String)> {
        let ask = self.asks.remove(&token.digest())?;
        (ask.until > now).then_some((ask.purpose, ask.home))
    }
}

#[cfg(test)]
mod tests;
