//! An app's Compose file, read, checked and held against what is there. The
//! page that edits it and whatever else mends an app come through here, and
//! save with [`super::cmd_app_compose`].

use super::{AppKind, Conflict, Invalid, Phase, Record, RunAs};
use crate::compose::{AppSource, ComposeText, Edition, SourceOf};
use crate::losos::Losos;
use crate::store::{StoreInstalled, StoreKind};
use serde_json::{json, Value};

/// The Compose file of one app, or of one there is not yet.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(names(release), new)]
pub struct AppEditor<'a>(&'a str);

impl AppEditor<'_> {
    /// `GET /api/apps/compose/{release}`: the text as it was saved, and the
    /// last one that ran when this one does not.
    ///
    /// # Errors
    /// No app has the name, or its files cannot be read.
    pub fn open<L: Losos + ?Sized>(self, losos: &mut L) -> anyhow::Result<Value> {
        let record = self.record(losos)?;
        let Some(source) = self.source(losos)? else {
            let why = format!("The box has no Compose file of {}.", self.0);
            return Err(Invalid::new(why).into());
        };
        let worked = match record.phase() {
            Phase::Failed => losos.load_source(SourceOf::App(self.0), Edition::Worked)?,
            _ => None,
        };
        let mut view = source.view();
        view["release"] = json!(self.0);
        view["title"] = record.view()["title"].take();
        view["revision"] = json!(source.revision());
        view["worked"] = json!(worked.map(|kept| kept.view()));
        Ok(view)
    }

    /// The text and files as they were saved.
    ///
    /// # Errors
    /// They are there but cannot be read.
    pub fn source<L: Losos + ?Sized>(self, losos: &mut L) -> anyhow::Result<Option<AppSource>> {
        losos.load_source(SourceOf::App(self.0), Edition::Saved)
    }

    fn record<L: Losos + ?Sized>(self, losos: &mut L) -> anyhow::Result<Record> {
        Record::check_release(self.0)?;
        let records = losos.load_app_records()?;
        let missing = || Invalid::new(format!("No app here is called {}.", self.0));
        let found = Record::of(&records, self.0).ok_or_else(missing)?;
        if found.kind() != AppKind::Compose {
            let why = "This app came from a chart, so it has no Compose file. Remove it and \
                       install it from the Store.";
            return Err(Conflict::new(why.into()).into());
        }
        Ok(found.clone())
    }

    /// Hold `source` to the rules its start applies and change nothing. The
    /// answer is the port of its page.
    ///
    /// # Errors
    /// [`Invalid`] with what the box refuses, [`Conflict`] where no apps run.
    pub fn check<L: Losos + ?Sized>(
        self,
        losos: &mut L,
        source: &AppSource,
    ) -> anyhow::Result<Option<u16>> {
        Record::check_release(self.0)?;
        let Some(config) = losos.apps_config() else {
            return Err(Conflict::none_here().into());
        };
        let records = losos.load_app_records()?;
        let services = Self::services(losos, None)?;
        let ctx = config.shaping(self.0, RunAs::Notshared, &records, services);
        let refused = |why: super::Refusal| Invalid::new(why.value().clone());
        let doc = ComposeText::new(source.compose()).read().map_err(refused)?;
        Ok(source.check(doc, &ctx).map_err(refused)?)
    }

    /// `POST /api/apps/check`: what the check says, as the page shows it.
    ///
    /// # Errors
    /// The box could not look.
    pub fn verdict(checked: anyhow::Result<Option<u16>>) -> anyhow::Result<Value> {
        match checked {
            Ok(port) => Ok(json!({ "problem": null, "port": port })),
            Err(error) => match error.downcast::<Invalid>() {
                Ok(why) => Ok(json!({ "problem": why.reason(), "port": null })),
                Err(error) => Err(error),
            },
        }
    }

    /// Refuse a save that started from another text than the one there now.
    /// A `new` app started from none.
    pub(super) fn unchanged<L: Losos + ?Sized>(
        self,
        losos: &mut L,
        revision: Option<&str>,
    ) -> anyhow::Result<()> {
        let Some(revision) = revision else {
            return Ok(());
        };
        let now = self.source(losos)?;
        if now.map_or_else(|| "new".into(), |source| source.revision()) == revision {
            return Ok(());
        }
        Err(Conflict::changed_meanwhile().into())
    }

    /// The port of every Store service's page but `apart`'s, and its name.
    pub(crate) fn services<L: Losos + ?Sized>(
        losos: &mut L,
        apart: Option<&str>,
    ) -> anyhow::Result<Vec<(u16, String)>> {
        let store = losos.load_store()?;
        let others = store
            .installed()
            .iter()
            .filter(|one| one.kind() == StoreKind::Service && Some(one.id().as_str()) != apart);
        let named = |one: &StoreInstalled| Some((one.page_port()?, one.name().clone()));
        Ok(others.filter_map(named).collect())
    }
}

#[cfg(test)]
mod tests;
