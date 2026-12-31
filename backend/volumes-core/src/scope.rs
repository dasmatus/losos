//! Whose copy a box holds. A sealed volume belongs to the box that made it,
//! and every other box files its copy under that box's name: two boxes may
//! use one name, and neither reads or changes what is the other's.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::{String, ToString as _};

use crate::message::{Reply, Request};
use crate::record::Record;

/// The name a sealed volume of another box has on this one.
pub struct Scope;

/// Another box that asks this one about its copies.
#[derive(Debug, losos_fields::Fields)]
#[fields(get(name), new)]
pub struct Guest {
    name: String,
    /// It came from an edge gateway's list and was never paired by a code.
    pooled: bool,
}

/// What a box's own copies tell the rules here.
pub trait Copies {
    /// Whether a copy is filed under `name`.
    fn has(&self, name: &str) -> bool;

    /// Whether the copy filed under `name` is one of a sealed volume.
    fn is_sealed(&self, name: &str) -> bool;

    /// Bytes the box still has for the copies of other boxes.
    fn spare(&self) -> u64;
}

impl Scope {
    fn prefix() -> &'static str {
        "pool."
    }

    /// `name` as the volume of the box `owner`, whose name ends in `.local`
    /// and has no other dot. `None` for any other box.
    #[must_use]
    pub fn of(owner: &str, name: &str) -> Option<String> {
        let label = owner.strip_suffix(".local")?;
        let plain = !label.is_empty()
            && label
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
        plain.then(|| format!("{}{owner}.{name}", Self::prefix()))
    }

    /// The box a filed name belongs to and what that box calls the volume.
    #[must_use]
    pub fn split(filed: &str) -> Option<(String, &str)> {
        let (label, name) = filed.strip_prefix(Self::prefix())?.split_once(".local.")?;
        Some((format!("{label}.local"), name))
    }

    /// Whether `filed` names another box's volume.
    #[must_use]
    pub fn is_scoped(filed: &str) -> bool {
        filed.starts_with(Self::prefix())
    }
}

impl Guest {
    /// The name this box files the guest's `name` under.
    fn filed(&self, name: &str, copies: &impl Copies) -> Option<String> {
        if Scope::is_scoped(name) {
            return None;
        }
        let scoped = Scope::of(&self.name, name);
        if self.pooled || scoped.as_deref().is_some_and(|name| copies.has(name)) {
            return scoped;
        }
        // A sealed volume under its own name is this box's.
        if copies.is_sealed(name) {
            return scoped;
        }
        Some(name.to_string())
    }

    /// The guest's request as this box's copies are asked it.
    ///
    /// # Errors
    /// The answer to give at once, when the guest may not ask this.
    pub fn enter(&self, mut asked: Request, copies: &impl Copies) -> Result<Request, Box<Reply>> {
        let refused = |why: &str| Box::new(Reply::Refused { why: why.into() });
        match &mut asked {
            Request::About | Request::List | Request::Deleted { .. } => return Ok(asked),
            Request::Find { name } => {
                let filed = self.filed(name, copies);
                *name = filed.ok_or(Box::new(Reply::Found { state: None }))?;
            }
            Request::Create { record } => {
                let filed = if record.sealed() {
                    Scope::of(&self.name, record.name())
                } else {
                    Some(record.name().clone())
                        .filter(|name| !self.pooled && !Scope::is_scoped(name))
                };
                let filed = filed.filter(|_| !Scope::is_scoped(record.name()));
                let filed = filed.ok_or_else(|| {
                    refused("a box paired by no code gets copies of sealed volumes only")
                })?;
                record.set_name(filed);
            }
            other => {
                let volume = other.volume_mut();
                let volume = volume.ok_or_else(|| refused("a request with no volume"))?;
                let filed = self
                    .filed(volume.name(), copies)
                    .ok_or(Box::new(Reply::Missing))?;
                volume.set_name(filed);
            }
        }
        if asked.grows() && asked.is_scoped() && copies.spare() == 0 {
            return Err(refused("this box has no room left for other boxes' copies"));
        }
        Ok(asked)
    }

    /// The answer as the guest may see it: its volumes under the names it
    /// gave them, and of the rest only what paired boxes have in common.
    #[must_use]
    pub fn leave(&self, mut reply: Reply) -> Reply {
        match &mut reply {
            Reply::Volumes { records } => {
                let all = core::mem::take(records);
                records.extend(all.into_iter().filter_map(|record| self.told(record)));
            }
            Reply::Found { state } => {
                let found = state.take();
                *state = found.and_then(|state| {
                    let record = self.told(state.record().clone())?;
                    Some(state.with_record(record))
                });
            }
            _ => {}
        }
        reply
    }

    fn told(&self, record: Record) -> Option<Record> {
        if let Some((owner, name)) = Scope::split(record.name()) {
            let name = name.to_string();
            // Whatever the record says: only sealed volumes are filed so.
            return (owner == self.name).then(|| record.with_name(name).with_sealed(true));
        }
        (!self.pooled && !record.sealed()).then_some(record)
    }
}

#[cfg(test)]
mod tests;
