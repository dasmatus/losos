//! The accounts the edge gateway keeps on this box
//! (`losos_people_core::shared_take`).

use losos_people_core::document::TakenOver;
use losos_people_core::refused::Refused;
use losos_people_core::shared::SharedPeople;
use losos_people_core::shared_take::{Local, Taken};

use super::{now, People};

impl People {
    /// Take the gateway's set over, in one write of the people file. When
    /// `also`, which goes first, fails, the gateway sends the set again.
    ///
    /// # Errors
    /// When it would leave no administrator, or the file cannot be written.
    pub(crate) fn take_shared(
        &self,
        from: TakenOver,
        set: &SharedPeople,
        local: &impl Local,
        also: impl FnOnce(&Taken) -> anyhow::Result<()>,
    ) -> anyhow::Result<Taken> {
        let mut taken = Taken::default();
        self.change(|doc| {
            taken = doc.take_shared(from, set, local, now())?;
            also(&taken)?;
            Ok(true)
        })?;
        Ok(taken)
    }

    /// What the box last took over, and from which gateway.
    pub(crate) fn taken_over(&self) -> anyhow::Result<Option<TakenOver>> {
        Ok(self.look()?.shared().clone())
    }

    /// Everyone whose account comes from the gateway.
    pub(crate) fn shared_names(&self) -> anyhow::Result<Vec<String>> {
        let doc = self.look()?;
        let shared = doc
            .users()
            .iter()
            .filter(|(_, held)| held.shared().is_some());
        Ok(shared.map(|(name, _)| name.clone()).collect())
    }

    /// Make the accounts of a gateway this box left its own.
    pub(crate) fn release_unless(&self, gateway: &str) -> anyhow::Result<bool> {
        self.change(|doc| Ok(doc.release_unless(gateway)))
    }

    /// End a moderator's suspension of `name`. The gateway's own stays.
    pub(crate) fn lift(&self, name: &str) -> anyhow::Result<()> {
        match self.set_disabled(name, false, None) {
            Err(why) if matches!(why.downcast_ref(), Some(Refused::ByGateway(_))) => Ok(()),
            done => done,
        }
    }
}
