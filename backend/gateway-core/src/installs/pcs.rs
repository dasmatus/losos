//! The PCs that asked, and the switch that lets them.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use losos_states::State;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::{Mac, Offers, Pc, Script, Seen};

/// How many are kept.
enum Room {
    /// Anyone on the network can ask, so the oldest that nobody accepted
    /// makes way.
    Pcs = 200,
}

/// What an installer that asked for its settings gets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handed {
    /// The settings: the PC installs now.
    Settings,
    /// Nothing until an admin accepts the PC.
    Wait,
    /// Nothing: it starts from its own disk.
    Refused,
}

/// What the edge keeps in its file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(open), set(open))]
pub struct Pcs {
    /// Whether the edge looks for boxes and answers PCs at all. Off until an
    /// admin turns it on.
    #[serde(default)]
    open: bool,
    #[serde(default)]
    pcs: BTreeMap<Mac, Pc>,
}

impl Pcs {
    /// A PC asked to boot. Returns whether it is a new one.
    pub fn ask(&mut self, mac: &Mac, seen: Seen, now: u64) -> bool {
        if let Some(pc) = self.pcs.get_mut(mac) {
            pc.set_seen(seen);
            pc.set_at(now);
            return false;
        }
        if self.pcs.len() >= Room::Pcs as usize {
            let idle = self
                .pcs
                .iter()
                .filter(|(_, pc)| *pc.state() != State::Accepted);
            let oldest = idle
                .min_by_key(|(_, pc)| pc.at())
                .map(|(mac, _)| mac.clone());
            match oldest {
                Some(oldest) => self.pcs.remove(&oldest),
                None => return false,
            };
        }
        self.pcs.insert(mac.clone(), Pc::waiting(seen, now));
        true
    }

    /// The box whose image a PC that asked now gets: the one it was accepted
    /// for, or any that has one ready.
    #[must_use]
    pub fn source<'text>(
        &'text self,
        mac: &Mac,
        offers: &'text Offers,
        now: u64,
    ) -> Option<&'text str> {
        let pc = self.pcs.get(mac)?;
        match pc.state() {
            State::Accepted => pc.from().as_deref(),
            _ => offers.first(now),
        }
    }

    /// What a PC that asked is told to do. `lease` is the address its
    /// installer asks for the settings of the box `from`.
    #[must_use]
    pub fn answer<'text>(
        &self,
        mac: &Mac,
        offers: &'text Offers,
        (from, lease): (Option<&str>, &'text str),
        now: u64,
    ) -> Script<'text> {
        let Some(pc) = self.pcs.get(mac).filter(|_| self.open) else {
            return Script::Disk;
        };
        let accepted = *pc.state() == State::Accepted;
        // One whose disks hold something starts them until it is accepted.
        if !accepted && (*pc.state() != State::Waiting || pc.used()) {
            return Script::Disk;
        }
        match from.and_then(|from| offers.ready(from, now)) {
            Some((image, _)) => Script::Install { image, lease },
            None => Script::Prepare { accepted },
        }
    }

    /// Let the PC install from the box `from`.
    ///
    /// # Errors
    /// With the sentence for the page.
    pub fn accept(
        &mut self,
        mac: &Mac,
        from: &str,
        offers: &Offers,
        now: u64,
    ) -> Result<(), &'static str> {
        if !offers.has(from, now) {
            return Err("no box of that name offers an image now");
        }
        self.pc(mac)?.accept(from);
        Ok(())
    }

    /// Send the PC to its own disk from now on.
    ///
    /// # Errors
    /// When it never asked.
    pub fn decline(&mut self, mac: &Mac) -> Result<(), &'static str> {
        self.pc(mac)?.decline();
        Ok(())
    }

    /// Take the PC off the list. It is a new one when it asks again.
    ///
    /// # Errors
    /// When it never asked.
    pub fn forget(&mut self, mac: &Mac) -> Result<(), &'static str> {
        self.pcs.remove(mac).map(|_| ()).ok_or(Self::unknown())
    }

    /// The PC's installer asks for the settings of the box `from`, and says
    /// whether its disks hold anything. Settings go out once: to a PC with
    /// empty disks, or to one an admin accepted.
    pub fn hand_over(&mut self, mac: &Mac, used: bool, from: &str) -> Handed {
        let open = self.open;
        let Some(pc) = self.pcs.get_mut(mac).filter(|_| open) else {
            return Handed::Refused;
        };
        match pc.state() {
            State::Waiting if used => {
                pc.set_used(true);
                Handed::Wait
            }
            State::Waiting | State::Accepted => {
                pc.finish(from);
                Handed::Settings
            }
            _ => Handed::Refused,
        }
    }

    fn pc(&mut self, mac: &Mac) -> Result<&mut Pc, &'static str> {
        self.pcs.get_mut(mac).ok_or(Self::unknown())
    }

    fn unknown() -> &'static str {
        "no PC with that address asked to boot"
    }

    /// The PCs as the page lists them, the last one to ask first.
    #[must_use]
    pub fn rows(&self) -> Vec<Value> {
        let mut pcs: Vec<_> = self.pcs.iter().collect();
        pcs.sort_by_key(|(_, pc)| core::cmp::Reverse(pc.at()));
        let row = |(mac, pc): (&Mac, &Pc)| {
            json!({
                "mac": mac,
                "model": pc.seen().model(),
                "askedAt": pc.at(),
                "state": pc.state().as_str(),
                "used": pc.used(),
                "from": pc.from(),
            })
        };
        pcs.into_iter().map(row).collect()
    }
}
