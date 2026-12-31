//! The Compose files of a fake box, by whose they are and which text it is.

use super::FakeLosos;
use crate::apps::Phase;
use crate::compose::{AppSource, ComposeSources, Edition, SourceOf};
use std::collections::BTreeMap;

/// What a fake box keeps of the Compose files, and of the starts they led to.
#[derive(Debug, Clone, Default, losos_fields::Fields)]
#[fields(edit)]
pub struct FakeSources {
    /// By the owner's name and the edition; an app and a service never
    /// share a name.
    texts: BTreeMap<(String, Edition), AppSource>,
    phases: BTreeMap<String, Phase>,
}

impl FakeSources {
    fn key(of: SourceOf<'_>, edition: Edition) -> (String, Edition) {
        let (SourceOf::App(name) | SourceOf::Service(name)) = of;
        (name.into(), edition)
    }

    /// Put a text there, as a box that has run a while would have it.
    pub fn put(&mut self, of: SourceOf<'_>, edition: Edition, source: AppSource) {
        self.texts.insert(Self::key(of, edition), source);
    }

    /// The text of `of`, if there is one.
    #[must_use]
    pub fn text(&self, of: SourceOf<'_>, edition: Edition) -> Option<&AppSource> {
        self.texts.get(&Self::key(of, edition))
    }
}

impl ComposeSources for FakeLosos {
    fn load_source(
        &mut self,
        of: SourceOf<'_>,
        edition: Edition,
    ) -> anyhow::Result<Option<AppSource>> {
        Ok(self.sources.text(of, edition).cloned())
    }

    fn save_source(
        &mut self,
        of: SourceOf<'_>,
        source: &AppSource,
        worked: bool,
    ) -> anyhow::Result<()> {
        let old = self
            .sources
            .texts
            .remove(&FakeSources::key(of, Edition::Saved));
        if let Some(old) = old.filter(|_| worked) {
            self.sources.put(of, Edition::Worked, old);
        }
        self.sources.put(of, Edition::Saved, source.clone());
        Ok(())
    }

    fn drop_source(&mut self, of: SourceOf<'_>) -> anyhow::Result<()> {
        for edition in [Edition::Saved, Edition::Worked] {
            self.sources.texts.remove(&FakeSources::key(of, edition));
        }
        Ok(())
    }

    fn service_phase(&mut self, id: &str) -> Phase {
        self.sources
            .phases
            .get(id)
            .copied()
            .unwrap_or(Phase::Installing)
    }

    fn service_asked(&mut self, id: &str) -> anyhow::Result<()> {
        self.sources.phases.insert(id.into(), Phase::Installing);
        Ok(())
    }
}
