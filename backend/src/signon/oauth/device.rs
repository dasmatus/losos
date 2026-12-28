//! The device code flow: a client asks for a code, a person approves or
//! denies it on the approval page, and the client polls until then.

use super::clients::{Client, GrantType};
use super::codes::{Opaque, UserCode};
use super::device_rows::{Answer, Pending};
use super::problem::Problem;
use super::{Holding, Issued, Oauth};
use crate::ring_crypto::RingCrypto;
use crate::signon::rules::Level;

/// The device code flow's timings, in seconds.
#[derive(Debug, Clone, Copy)]
pub enum Pace {
    /// How long a code waits for a person.
    Expiry,
    /// How often a client may poll at first.
    Interval,
    /// What each `slow_down` adds to the interval.
    Step,
}

impl Pace {
    /// The timing in seconds.
    #[must_use]
    pub fn seconds(self) -> u64 {
        match self {
            Self::Expiry => 600,
            Self::Interval | Self::Step => 5,
        }
    }
}

/// The device authorization answer, before the addresses are added.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take(device_code))]
pub struct Started {
    device_code: String,
    user_code: String,
    expires_in: u64,
    interval: u64,
}

impl Oauth {
    /// The public client `id` that may use `grant`.
    pub(crate) fn public_client(&self, id: &str, grant: GrantType) -> Result<&Client, Problem> {
        let client = self.clients.get(id).ok_or(Problem::InvalidClient)?;
        if client.introspect() || !client.allows(grant) {
            return Err(Problem::UnauthorizedClient);
        }
        Ok(client)
    }

    /// The scopes granted for `asked`: all of the client's when it names
    /// none, else those it named, each one the client's.
    fn scope(client: &Client, asked: Option<&str>) -> Result<String, Problem> {
        let mut granted: Vec<&str> = Vec::new();
        for scope in asked.unwrap_or_default().split_whitespace() {
            if !client.scopes().iter().any(|known| known == scope) {
                return Err(Problem::InvalidScope);
            }
            if !granted.contains(&scope) {
                granted.push(scope);
            }
        }
        if granted.is_empty() {
            return Ok(client.scopes().join(" "));
        }
        Ok(granted.join(" "))
    }

    /// Begin a device code for `client_id`, asked at `host`.
    ///
    /// # Errors
    /// A [`Problem`] for an unknown client, a bad scope or a store failure.
    pub fn authorize(
        &self,
        client_id: &str,
        scope: Option<&str>,
        host: &str,
        now: u64,
    ) -> Result<Started, Problem> {
        let client = self.public_client(client_id, GrantType::DeviceCode)?;
        let scope = Self::scope(client, scope)?;
        let device_code = Opaque::Device
            .fresh(&RingCrypto)
            .map_err(|e| Problem::logged(&e))?;
        let mut tries = 0;
        loop {
            let user_code = UserCode::Letters
                .fresh(&RingCrypto)
                .map_err(|e| Problem::logged(&e))?;
            let pending = Pending::build()
                .digest(Opaque::digest(&device_code))
                .user_code(user_code.clone())
                .client(client.id().clone())
                .scope(scope.clone())
                .host(host.to_ascii_lowercase())
                .expires(now + Pace::Expiry.seconds())
                .interval(Pace::Interval.seconds())
                .polled(None)
                .answer(Answer::Waiting)
                .name(None)
                .level(Level::OneFactor)
                .done();
            match self.grants.put_device(&pending) {
                Ok(()) => {
                    return Ok(Started {
                        device_code,
                        user_code,
                        expires_in: Pace::Expiry.seconds(),
                        interval: Pace::Interval.seconds(),
                    })
                }
                // A clash of user codes is rare; draw again.
                Err(e) if tries >= 3 => return Err(Problem::logged(&e)),
                Err(_) => tries += 1,
            }
        }
    }

    /// One poll of `device_code` by `client_id` at `now`.
    ///
    /// # Errors
    /// `authorization_pending` and `slow_down` while waiting, and the
    /// final `access_denied`, `expired_token` or `invalid_grant`.
    pub fn poll(&self, client_id: &str, device_code: &str, now: u64) -> Result<Issued, Problem> {
        let client = self.public_client(client_id, GrantType::DeviceCode)?;
        let digest = Opaque::digest(device_code);
        let pending = self
            .grants
            .device(&digest)
            .map_err(|e| Problem::logged(&e))?;
        let Some(pending) = pending.filter(|p| *p.client() == *client.id()) else {
            return Err(Problem::InvalidGrant);
        };
        if now >= pending.expires() {
            self.grants
                .drop_device(&digest)
                .map_err(|e| Problem::logged(&e))?;
            return Err(Problem::ExpiredToken);
        }
        let name = pending.name().clone().unwrap_or_default();
        match pending.answer() {
            Answer::Waiting => Err(self.wait(&pending, now)),
            Answer::Denied => {
                self.grants
                    .drop_device(&digest)
                    .map_err(|e| Problem::logged(&e))?;
                Err(Problem::AccessDenied)
            }
            Answer::Approved => {
                self.grants
                    .drop_device(&digest)
                    .map_err(|e| Problem::logged(&e))?;
                if self.holder(&name).is_none() {
                    return Err(Problem::AccessDenied);
                }
                let holding = Holding {
                    name: &name,
                    level: pending.level(),
                    scope: pending.scope(),
                    host: pending.host(),
                };
                self.mint(client, &holding, now, None)
            }
        }
    }

    /// Answer a poll on a waiting code: too soon after the last, slow down.
    fn wait(&self, pending: &Pending, now: u64) -> Problem {
        let early = pending
            .polled()
            .is_some_and(|last| now.saturating_sub(last) < pending.interval());
        let interval = pending.interval() + if early { Pace::Step.seconds() } else { 0 };
        if let Err(e) = self.grants.polled(pending.digest(), now, interval) {
            return Problem::logged(&e);
        }
        if early {
            Problem::SlowDown
        } else {
            Problem::AuthorizationPending
        }
    }
}
