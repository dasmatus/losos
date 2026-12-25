//! `schizo.json` and every change to it: the setting, the computers and the
//! wipe order.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString as _};
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::{Device, Onion, Peer, Policy, Reported, Wipe};

/// The document lososd keeps.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Document {
    #[serde(default)]
    on: bool,
    /// The full form: the duress code is armed.
    #[serde(default)]
    full: bool,
    /// When it last changed.
    #[serde(default)]
    since: u64,
    /// The duress code's argon2id hash, while `full`.
    #[serde(default)]
    duress: Option<String>,
    #[serde(default)]
    devices: BTreeMap<String, Device>,
    #[serde(default)]
    wipe: Option<Wipe>,
}

impl Document {
    /// Whether schizo mode is on.
    #[must_use]
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// The setting and the computers, for the owner's pages. Never a hash.
    #[must_use]
    pub fn status(&self) -> Value {
        json!({
            "on": self.on,
            "full": self.full,
            "since": self.since,
            "devices": self.devices.iter().map(|(id, device)| json!({
                "id": id,
                "name": device.name(),
                "seen": device.seen(),
                "wiped": device.wiped(),
                "onion": device.onion(),
            })).collect::<Vec<_>>(),
            "wipe": self.wipe.as_ref().map(|wipe| json!({ "id": wipe.id(), "at": wipe.at() })),
        })
    }

    /// Turn schizo mode on or off. `duress` is the hash of the code
    /// [`super::Duress::wanted`] let through, for the full form alone; off
    /// takes the full form, and the code, with it.
    pub fn set(&mut self, on: bool, full: bool, duress: Option<String>, now: u64) {
        let full = on && full;
        if self.on != on || self.full != full || duress.is_some() {
            self.since = now;
        }
        self.on = on;
        self.full = full;
        self.duress = duress;
    }

    /// What computer `id` (`name` in the directory) is told when it checks
    /// in, which also counts as seeing it. `onion` is its own Tor address,
    /// if it has one by now; `box_onion` the box's.
    pub fn policy(
        &mut self,
        id: &str,
        name: &str,
        onion: Option<&str>,
        box_onion: Option<&str>,
        now: u64,
    ) -> Policy {
        let device = self.devices.entry(id.to_string()).or_default();
        device.set_name(name.to_string());
        device.set_seen(Some(now));
        if let Some(onion) = onion.filter(|name| Onion::is_valid(name)) {
            device.set_onion(Some(onion.to_string()));
        }
        let confirmed = device.wiped().is_some();
        let order = self.wipe.as_ref().filter(|_| !confirmed);
        Policy::build()
            .on(self.on)
            .full(self.full)
            .since(self.since)
            .duress(self.duress.clone().filter(|_| self.full))
            .wipe(order.map(|wipe| wipe.id().clone()))
            .peers(self.peers(id, box_onion))
            .done()
    }

    /// The Tor addresses `id` is told, only while schizo mode is on: off,
    /// each computer goes back to the network it is on.
    fn peers(&self, id: &str, box_onion: Option<&str>) -> Vec<Peer> {
        if !self.on {
            return Vec::new();
        }
        let of_box = box_onion.filter(|name| Onion::is_valid(name)).map(|onion| {
            Peer::build()
                .id("box".into())
                .name("box".into())
                .onion(onion.to_string())
                .done()
        });
        let others = self.devices.iter().filter(|(other, _)| *other != id);
        of_box
            .into_iter()
            .chain(others.filter_map(|(other, device)| {
                Some(
                    Peer::build()
                        .id(other.clone())
                        .name(device.name().clone())
                        .onion(device.onion().clone()?)
                        .done(),
                )
            }))
            .collect()
    }

    /// `id` confirms order `wipe` and is about to carry it out. False when
    /// that is not the order out, or `id` never checked in to hear it.
    pub fn ack(&mut self, id: &str, wipe: &str, now: u64) -> bool {
        if self.wipe.as_ref().map(|order| order.id().as_str()) != Some(wipe) {
            return false;
        }
        let Some(device) = self.devices.get_mut(id) else {
            return false;
        };
        device.wiped_mut().get_or_insert(now);
        true
    }

    /// `id` reports a code typed at its login. The first that `matches` the
    /// hash starts the wipe order, named with the random `nonce`, and `id`
    /// counts as having confirmed it: it is already wiping itself.
    /// # Errors
    /// When `nonce` fails; then nothing is ordered.
    pub fn report<Fault>(
        &mut self,
        id: &str,
        matches: impl FnOnce(&str) -> bool,
        nonce: impl FnOnce() -> Result<String, Fault>,
        now: u64,
    ) -> Result<Reported, Fault> {
        if !(self.full && self.duress.as_deref().is_some_and(matches)) {
            return Ok(Reported::Wrong);
        }
        let first = self.wipe.is_none();
        if first {
            self.wipe = Some(
                Wipe::build()
                    .id(format!("wipe_{}", nonce()?))
                    .at(now)
                    .from(id.to_string())
                    .done(),
            );
            for device in self.devices.values_mut() {
                device.set_wiped(None);
            }
        }
        let device = self.devices.entry(id.to_string()).or_default();
        device.wiped_mut().get_or_insert(now);
        Ok(if first {
            Reported::Wipe
        } else {
            Reported::Already
        })
    }

    /// Computers that have checked in and not confirmed the order yet, by
    /// name.
    #[must_use]
    pub fn waiting(&self) -> Vec<String> {
        if self.wipe.is_none() {
            return Vec::new();
        }
        self.devices
            .values()
            .filter(|device| device.wiped().is_none())
            .map(|device| device.name().clone())
            .collect()
    }
}
