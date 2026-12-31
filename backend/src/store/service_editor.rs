//! A Store service's Compose file. The Store makes one for every service;
//! an administrator can put their own in its place, and go back.

use super::{AdminAct, Missing, Ports, StoreInstalled, StoreKind};
use crate::apps::{AppEditor, Config, Conflict, Invalid, Phase, Record, Refusal, RunAs};
use crate::compose::{AppSource, ComposeText, Edition, SourceOf};
use crate::losos::Losos;
use serde_json::{json, Value};

/// The Compose file of the service with this `ins-…`.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(names(id), new)]
pub struct ServiceEditor<'a>(&'a str);

impl ServiceEditor<'_> {
    /// `GET /api/store/installed/{id}/compose`.
    ///
    /// # Errors
    /// No service has the id, the box has not made its file yet, or the
    /// caller is not an administrator: the file holds its passwords.
    pub fn open<L: Losos + ?Sized>(self, losos: &mut L, admin: bool) -> anyhow::Result<Value> {
        AdminAct::ChangeService.allow(admin)?;
        let record = self.record(losos)?;
        let source = self.source(losos, &record)?;
        let own = record.compose().is_some();
        let worked = if own && losos.service_phase(self.0) == Phase::Failed {
            losos.load_source(SourceOf::Service(self.0), Edition::Worked)?
        } else {
            None
        };
        let mut view = source.view();
        view["id"] = json!(self.0);
        view["name"] = json!(record.name());
        view["own"] = json!(own);
        view["revision"] = json!(source.revision());
        view["worked"] = json!(worked.map(|kept| kept.view()));
        Ok(view)
    }

    /// Hold `source` to the rules its start applies and change nothing. The
    /// answer is the port of its page.
    ///
    /// # Errors
    /// [`Invalid`] with what the box refuses, and as [`Self::open`].
    pub fn check<L: Losos + ?Sized>(
        self,
        losos: &mut L,
        source: &AppSource,
        admin: bool,
    ) -> anyhow::Result<Option<u16>> {
        AdminAct::ChangeService.allow(admin)?;
        let record = self.record(losos)?;
        let records = losos.load_app_records()?;
        let services = AppEditor::services(losos, Some(self.0))?;
        let run_as = record.run_as().unwrap_or(RunAs::Notshared);
        // The check only needs a name for the data folder; the sync worker
        // knows the folder itself.
        let ctx = Self::config(losos)?
            .shaping(self.0, run_as, &records, services)
            .with_service(Some("/data".into()));
        let refused = |why: Refusal| Invalid::new(why.value().clone());
        let doc = ComposeText::new(source.compose()).read().map_err(refused)?;
        Ok(source.check(doc, &ctx).map_err(refused)?)
    }

    /// `POST /api/store/installed/{id}/compose`: run the service from
    /// `source` from now on, unless the file changed since it was opened.
    ///
    /// # Errors
    /// As [`Self::check`], and when the files cannot be written.
    pub fn save<L: Losos + ?Sized>(
        self,
        losos: &mut L,
        source: &AppSource,
        revision: Option<&str>,
        admin: bool,
    ) -> anyhow::Result<Value> {
        let port = self.check(losos, source, admin)?;
        let mut record = self.record(losos)?;
        if let Some(revision) = revision {
            if self.source(losos, &record)?.revision() != revision {
                return Err(Conflict::changed_meanwhile().into());
            }
        }
        let front = match port {
            Some(_) if !record.has_front() => Some(Self::free_front(losos)?),
            _ => None,
        };
        let worked = record.compose().is_some() && losos.service_phase(self.0) == Phase::Running;
        losos.save_source(SourceOf::Service(self.0), source, worked)?;
        record.give_compose(source.revision(), port, front);
        Self::keep(losos, &record)?;
        self.open(losos, admin)
    }

    /// `DELETE /api/store/installed/{id}/compose`: run the service as the
    /// Store has it again.
    ///
    /// # Errors
    /// As [`Self::open`], and when the records cannot be written.
    pub fn reset<L: Losos + ?Sized>(self, losos: &mut L, admin: bool) -> anyhow::Result<Value> {
        AdminAct::ChangeService.allow(admin)?;
        let mut record = self.record(losos)?;
        if record.compose().is_some() {
            record.take_compose();
            Self::keep(losos, &record)?;
            losos.drop_source(SourceOf::Service(self.0))?;
        }
        Ok(json!({ "id": self.0, "own": false }))
    }

    /// The text the service runs from: its own, else the Store's. The box
    /// keeps the Store's with its secrets left out; the record has them.
    fn source<L: Losos + ?Sized>(
        self,
        losos: &mut L,
        record: &StoreInstalled,
    ) -> anyhow::Result<AppSource> {
        let edition = if record.compose().is_some() {
            Edition::Saved
        } else {
            Edition::Stores
        };
        let found = losos.load_source(SourceOf::Service(self.0), edition)?;
        let missing = || {
            Conflict::new(format!(
                "The box has not set {} up yet. Try again in a moment.",
                record.name()
            ))
        };
        let found = found.ok_or_else(missing)?;
        Ok(match edition {
            Edition::Stores => found.filled(|key| record.value_text(key)),
            _ => found,
        })
    }

    fn record<L: Losos + ?Sized>(self, losos: &mut L) -> anyhow::Result<StoreInstalled> {
        let store = losos.load_store()?;
        let mut all = store.installed().iter();
        let found = all.find(|one| one.id() == self.0 && one.kind() == StoreKind::Service);
        let missing = || Missing::new("no installed service has that id".into());
        Ok(found.cloned().ok_or_else(missing)?)
    }

    fn config<L: Losos + ?Sized>(losos: &mut L) -> anyhow::Result<Config> {
        Ok(losos.apps_config().ok_or_else(Conflict::none_here)?)
    }

    /// A port on the LAN for a page the service did not have before.
    fn free_front<L: Losos + ?Sized>(losos: &mut L) -> anyhow::Result<u16> {
        let open = Self::config(losos)?.open_ports();
        let apps = losos.load_app_records()?;
        let store = losos.load_store()?;
        let theirs = apps.iter().flat_map(Record::ports);
        let ports = Ports::new(open, store.installed(), theirs);
        Ok(ports.free_front()?)
    }

    /// Write `record` over the one with its id. Its own file goes last: that
    /// is what the sync worker waits for.
    fn keep<L: Losos + ?Sized>(losos: &mut L, record: &StoreInstalled) -> anyhow::Result<()> {
        let mut state = losos.load_store()?;
        let all = state.installed_mut().iter_mut();
        for old in all.filter(|old| old.id() == record.id()) {
            *old = record.clone();
        }
        losos.save_store(&state)?;
        losos.service_asked(record.id())?;
        losos.save_installed(record)
    }
}

#[cfg(test)]
mod tests;
