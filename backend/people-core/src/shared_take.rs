//! Taking over the people an edge gateway keeps for its boxes
//! ([`crate::shared`]). The person who claimed this box is left alone: their
//! account is this box's own, whatever the gateway says about the name.

use alloc::collections::BTreeSet;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::account_name::AccountName;
use crate::document::{Document, TakenOver};
use crate::group::Group;
use crate::record::{Record, SharedMark};
use crate::refused::Refused;
use crate::shared::{SharedPeople, SharedPerson};

/// What the box knows about its people beside the people file.
pub trait Local {
    /// When `name` last set a password here (Unix time); 0 when unknown.
    fn password_at(&self, name: &str) -> u64;
    /// Whether a moderator of this box suspended `name`.
    fn suspended(&self, name: &str) -> bool;
    /// The mail address this box makes for `name`.
    fn address(&self, name: &str) -> String;
}

/// What a take-over leaves to do outside the people file.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Taken {
    /// Accounts that are gone.
    removed: Vec<String>,
    /// Passwords the gateway replaced, with when each was set.
    passwords: Vec<(String, u64)>,
    /// People whose second factors the gateway took away.
    factors: Vec<String>,
}

impl Document {
    /// Bring the accounts in step with `set`, which `from` sent. An account it
    /// made and no longer names goes; one that only this box has stays.
    ///
    /// # Errors
    /// The last administrator would go; the caller then writes nothing.
    pub fn take_shared(
        &mut self,
        from: TakenOver,
        set: &SharedPeople,
        local: &impl Local,
        now: u64,
    ) -> Result<Taken, Refused> {
        self.release_unless(from.gateway());
        let mut taken = Taken::default();
        for name in self.gone(set) {
            self.give_up(&name, now);
            taken.removed.push(name);
        }
        for (name, person) in set.people() {
            if AccountName::check(name).is_ok() {
                self.take_person(name, person, local, now, &mut taken);
            }
        }
        *self.shared_mut() = Some(from);
        self.still_has_admin()?;
        Ok(taken)
    }

    /// The accounts of the gateway that `set` no longer has.
    fn gone(&self, set: &SharedPeople) -> Vec<String> {
        self.users()
            .iter()
            .filter(|(name, record)| {
                record.shared().is_some()
                    && !record.is_in(Group::Owner)
                    && !set.people().contains_key(*name)
            })
            .map(|(name, _)| name.clone())
            .collect()
    }

    fn take_person(
        &mut self,
        name: &str,
        person: &SharedPerson,
        local: &impl Local,
        now: u64,
        taken: &mut Taken,
    ) {
        if !self.users().contains_key(name) {
            let record = Record::build()
                .disabled(false)
                .displayname(Self::shown_name(name, person.display_name()))
                .password(String::new())
                .email(local.address(name))
                .groups(Vec::new())
                .vouched_sequence(0)
                .sign_ins_from(self.take_over(name))
                .shared(None)
                .done();
            self.users_mut().insert(name.to_string(), record);
        }
        let Some(record) = self.users_mut().get_mut(name) else {
            return;
        };
        if record.is_in(Group::Owner) {
            return;
        }
        record.replace_access(&Self::given(person.groups()));
        let newest =
            record.password().is_empty() || person.password_at() >= local.password_at(name);
        if newest && record.password() != person.password() {
            record.set_password(person.password().clone());
            taken
                .passwords
                .push((name.to_string(), person.password_at()));
        }
        let before = record.shared().clone();
        if before.as_ref().map_or(0, SharedMark::factors_reset) < person.factors_reset() {
            taken.factors.push(name.to_string());
        }
        let suspended = person.suspended() || local.suspended(name);
        if record.disabled() != suspended {
            record.set_disabled(suspended, now);
        }
        let mark = SharedMark::new(person.suspended(), person.factors_reset());
        record.set_shared(Some(mark));
    }

    /// The access a gateway may give: never the owner's place on a box, nor
    /// the marks lososd keeps itself.
    fn given(groups: &[String]) -> Vec<String> {
        let kept = |group: &&String| !Group::outlasts_access(group);
        let groups: BTreeSet<&String> = groups.iter().filter(kept).collect();
        groups.into_iter().cloned().collect()
    }

    /// The gateway's accounts become this box's own, unless they come from
    /// `gateway`. Says whether there was anything to change. A person the
    /// gateway kept out stays out until an administrator here lets them in.
    pub fn release_unless(&mut self, gateway: &str) -> bool {
        let same = |from: &TakenOver| from.gateway() == gateway;
        if self.shared().as_ref().is_none_or(same) {
            return false;
        }
        for record in self.users_mut().values_mut() {
            record.set_shared(None);
        }
        *self.shared_mut() = None;
        true
    }
}
