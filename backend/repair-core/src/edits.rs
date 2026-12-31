//! Turning each change into an edit, once it is allowed.

use alloc::borrow::ToOwned;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::{format, vec};

use serde_json::{json, Value};

use super::change::Target;
use super::compose_env::ComposeEnv;
use super::guard::Guard;
use super::{Change, Edit, Kind, Refused, Step, Veil};

/// Draws the new secret with a number and a length.
pub(crate) type Draw<'a> = &'a mut dyn FnMut(usize, usize) -> String;

/// The edits of one proposal so far.
pub(crate) struct Edits<'a> {
    kind: Kind,
    compose: &'a Value,
    veil: &'a Veil,
    guard: Guard,
    made: Vec<Edit>,
    /// New settings already added to a service's list.
    added: Vec<String>,
}

impl<'a> Edits<'a> {
    pub(crate) fn new(kind: Kind, compose: &'a Value, veil: &'a Veil) -> Self {
        Self {
            kind,
            compose,
            veil,
            guard: Guard::new(compose),
            made: Vec::new(),
            added: Vec::new(),
        }
    }

    /// The edits in an order in which no place moves under a later one.
    pub(crate) fn done(self) -> Vec<Edit> {
        let (mut sets, mut gone): (Vec<Edit>, Vec<Edit>) = self
            .made
            .into_iter()
            .partition(|edit| edit.value().is_some());
        gone.sort_by(|one, other| other.path().cmp(one.path()));
        sets.extend(gone);
        sets
    }

    pub(crate) fn take(&mut self, change: &Change, draw: Draw<'_>) -> Result<(), Refused> {
        if change.set() == Target::Port {
            return self.port(change);
        }
        let name = self
            .veil
            .name(change.service())
            .ok_or(Refused::Unknown)?
            .to_owned();
        let service = self
            .compose
            .get("services")
            .and_then(|services| services.get(&name))
            .ok_or(Refused::Unknown)?;
        let reach = self.kind.reach();
        match change.set() {
            Target::Environment => self.environment(&name, service, change, draw),
            Target::Command => self.words(&name, service, change, draw),
            Target::Healthcheck if reach.healthcheck() => self.words(&name, service, change, draw),
            Target::ImageTag if reach.image_tag() => self.image_tag(&name, service, change),
            Target::VolumePath if reach.volumes() => self.volume(&name, service, change),
            _ => Err(Refused::Reach),
        }
    }

    pub(crate) fn veil(&self) -> &'a Veil {
        self.veil
    }

    pub(crate) fn guard(&self) -> &Guard {
        &self.guard
    }

    /// The name behind an alias.
    pub(crate) fn real(&self, alias: &str) -> Result<&'a str, Refused> {
        self.veil.name(alias).ok_or(Refused::Unknown)
    }

    pub(crate) fn put(&mut self, service: &str, way: Vec<Step>, value: Option<Value>) {
        let mut path = vec![Step::Key("services".into()), Step::Key(service.to_owned())];
        path.extend(way);
        self.made.push(Edit::new(path, value));
    }

    fn port(&mut self, change: &Change) -> Result<(), Refused> {
        let port = change
            .to()
            .as_u64()
            .and_then(|port| u16::try_from(port).ok());
        let port = port.filter(|port| *port > 0).ok_or(Refused::Shape)?;
        let path = vec![Step::Key("x-losos".into()), Step::Key("port".into())];
        self.made.push(Edit::new(path, Some(json!(port))));
        Ok(())
    }

    fn environment(
        &mut self,
        name: &str,
        service: &Value,
        change: &Change,
        draw: Draw<'_>,
    ) -> Result<(), Refused> {
        let key = change.name();
        if !ComposeEnv::is_name(key) {
            return Err(Refused::Shape);
        }
        let env = ComposeEnv::of(service);
        let value = match change.to() {
            Value::Null => None,
            Value::String(text) => Some(text.clone()),
            Value::Number(number) => Some(number.to_string()),
            Value::Bool(flag) => Some(flag.to_string()),
            _ => return Err(Refused::Shape),
        };
        let Some(asked) = value else {
            Guard::removal(key)?;
            env.value(key).ok_or(Refused::Unknown)?;
            let last = env
                .place(key)
                .map_or_else(|| Step::Key(key.clone()), Step::Place);
            self.put(name, vec![Step::Key("environment".into()), last], None);
            return Ok(());
        };
        let lifted = self.veil.lift(&asked, draw)?;
        if env.value(key).as_deref() != Some(lifted.as_str()) {
            self.guard.setting(key, &asked, &lifted)?;
        }
        let (last, value) = if env.is_list() {
            let place = env
                .place(key)
                .unwrap_or_else(|| self.next_place(name, key, &env));
            (Step::Place(place), json!(format!("{key}={lifted}")))
        } else if env.is_missing() || env.place(key).is_none() {
            (Step::Key(key.clone()), json!(lifted))
        } else {
            return Err(Refused::Shape);
        };
        self.put(
            name,
            vec![Step::Key("environment".into()), last],
            Some(value),
        );
        Ok(())
    }

    /// The place of a setting that is new in a list.
    fn next_place(&mut self, service: &str, key: &str, env: &ComposeEnv<'_>) -> usize {
        let start = format!("{service} ");
        let added = [&start, key].concat();
        let known = self
            .added
            .iter()
            .filter(|one| one.starts_with(&start))
            .position(|one| *one == added);
        let at = known.unwrap_or_else(|| {
            self.added.push(added);
            self.added
                .iter()
                .filter(|one| one.starts_with(&start))
                .count()
                - 1
        });
        env.length() + at
    }
}
