//! Signing in to the gateway: the password, then a code, then a session.
//! In memory only, so a restart of the gateway signs everyone out.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};

use losos_people_core::random::Random;
use losos_sign_in_core::factor::totp::Totp;
use losos_sign_in_core::throttle::{Key, Throttle};
use losos_sign_in_core::token::Token;

use crate::admins::Admins;
use crate::next::Next;
use crate::refusal::Refusal;
use crate::session::Session;

/// The door's own numbers.
#[derive(Debug, Clone, Copy)]
enum Limit {
    /// Seconds between the password and the code.
    Ticket,
    /// Sign-ins half done, and sessions, kept at most.
    Kept,
}

impl Limit {
    const fn value(self) -> u64 {
        match self {
            Self::Ticket => 600,
            Self::Kept => 256,
        }
    }
}

/// Someone who gave the right password and still owes a code.
#[derive(Debug)]
struct Ticket {
    name: String,
    /// The app they are setting up, when they had none.
    new: Option<Totp>,
    until: u64,
}

/// Every sign-in under way, every session, and the wrong tries.
#[derive(Debug, Default)]
pub struct Door {
    tickets: BTreeMap<String, Ticket>,
    sessions: BTreeMap<String, Session>,
    throttle: Throttle,
}

impl Door {
    /// Whether `name` may be tried now.
    ///
    /// # Errors
    /// After thirty wrong tries within two minutes, for five minutes.
    pub fn may_try(&self, name: &str, now: u64) -> Result<(), Refusal> {
        if self.throttle.banned(&[Key::Name(name)], now) {
            Err(Refusal::Banned)
        } else {
            Ok(())
        }
    }

    /// The password was wrong, or there is no such admin.
    pub fn refuse(&mut self, name: &str, now: u64) -> Refusal {
        self.throttle.fail(&[Key::Name(name)], now);
        Refusal::Wrong
    }

    /// The password was right: a code comes next, or first an app.
    ///
    /// # Errors
    /// There are no random bytes.
    pub fn password_was_right(
        &mut self,
        admins: &Admins,
        name: &str,
        now: u64,
        random: &impl Random,
    ) -> Result<Next, Refusal> {
        let new = (!admins.has_factor(name))
            .then(|| Totp::fresh(random))
            .transpose()
            .map_err(|_| Refusal::NoRandom)?;
        let token = Token::fresh(random).map_err(|_| Refusal::NoRandom)?;
        self.tickets.retain(|_, ticket| ticket.until > now);
        Self::make_room(&mut self.tickets, |ticket| ticket.until);
        let ticket = Ticket {
            name: name.to_string(),
            new: new.clone(),
            until: now + Limit::Ticket.value(),
        };
        self.tickets.insert(token.digest(), ticket);
        Ok(Next::new(token, new, name))
    }

    /// The code for `ticket`: whose session begins, and its token. `admins`
    /// has changed and has to be written down before the token is given out.
    ///
    /// # Errors
    /// The code is wrong, was used, or came too late.
    pub fn code(
        &mut self,
        admins: &mut Admins,
        ticket: &str,
        code: &str,
        now: u64,
        random: &impl Random,
    ) -> Result<(String, Token), Refusal> {
        let digest = Token::parse(ticket).ok_or(Refusal::Late)?.digest();
        let asked = self.tickets.get(&digest);
        let asked = asked.filter(|held| held.until > now).ok_or(Refusal::Late)?;
        let name = asked.name.clone();
        if self.throttle.banned(&[Key::Inside(&name)], now) {
            return Err(Refusal::Banned);
        }
        let taken = match &asked.new {
            Some(app) => admins.set_up(&name, app, code, now),
            None => admins.take_code(&name, code, now),
        };
        if let Err(refused) = taken {
            if refused == Refusal::Wrong {
                self.throttle.fail(&[Key::Inside(&name)], now);
            }
            return Err(refused);
        }
        self.tickets.remove(&digest);
        self.throttle.succeed(Key::Inside(&name));
        self.begin(name, now, random)
    }

    /// Begin a session for `name`, who showed who they are.
    ///
    /// # Errors
    /// There are no random bytes.
    pub fn begin(
        &mut self,
        name: String,
        now: u64,
        random: &impl Random,
    ) -> Result<(String, Token), Refusal> {
        let token = Token::fresh(random).map_err(|_| Refusal::NoRandom)?;
        self.sessions.retain(|_, session| session.live(now));
        Self::make_room(&mut self.sessions, Session::seen);
        let session = Session::begin(name.clone(), now);
        self.sessions.insert(token.digest(), session);
        Ok((name, token))
    }

    /// Whose session `token` opens.
    pub fn who(&mut self, token: &str, now: u64) -> Option<String> {
        let digest = Token::parse(token)?.digest();
        let session = self.sessions.get_mut(&digest)?;
        if !session.live(now) {
            self.sessions.remove(&digest);
            return None;
        }
        Some(session.used(now).to_string())
    }

    /// End the session `token` opens.
    pub fn leave(&mut self, token: &str) {
        if let Some(token) = Token::parse(token) {
            self.sessions.remove(&token.digest());
        }
    }

    /// End every session and sign-in of `name`: they were removed, or their
    /// password changed.
    pub fn turn_out(&mut self, name: &str) {
        self.sessions.retain(|_, session| session.name() != name);
        self.tickets.retain(|_, ticket| ticket.name != name);
    }

    /// Room for one more: the one with the lowest `age` goes.
    fn make_room<T>(kept: &mut BTreeMap<String, T>, age: impl Fn(&T) -> u64) {
        if (kept.len() as u64) < Limit::Kept.value() {
            return;
        }
        let oldest = kept.iter().min_by_key(|(_, one)| age(one));
        if let Some(key) = oldest.map(|(key, _)| key.clone()) {
            kept.remove(&key);
        }
    }
}

#[cfg(test)]
mod tests;
