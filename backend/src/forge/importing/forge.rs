//! Another forge, as an import asks it.

use crate::forge::Outside;
use losos_forge_core::import::{About, Asked, Listed, Question, Site, Source, Trouble};
use losos_forge_core::outside::Ask;
use serde::de::DeserializeOwned;
use std::process::Stdio;

/// One repository there, or a person or group with several.
#[derive(Clone, losos_fields::Fields)]
#[fields(get(source), new)]
pub(super) struct Forge {
    outside: Outside,
    source: Source,
    /// Kept in memory while the import runs, and nowhere else.
    token: Option<String>,
}

impl Forge {
    /// The same site and token for the repository `source`.
    pub(super) fn beside(&self, source: &Source) -> Forge {
        Forge {
            source: source.clone(),
            ..self.clone()
        }
    }

    pub(super) const fn has_token(&self) -> bool {
        self.token.is_some()
    }

    fn read(&self, asked: &impl Asked) -> Result<Vec<u8>, Trouble> {
        let answer = self.outside.ask(&Ask::Page {
            source: self.source.clone(),
            path: asked.path(&self.source),
            token: self.token.clone(),
        });
        let Some(trouble) = Trouble::of(self.source.site(), &answer) else {
            return Ok(answer.body().clone());
        };
        tracing::warn!(
            host = %self.source.host(),
            status = answer.status(),
            why = %answer.error(),
            "a question of an import was not answered"
        );
        Err(trouble)
    }

    pub(super) fn one<T: DeserializeOwned>(&self, asked: &impl Asked) -> Result<T, Trouble> {
        serde_json::from_slice(&self.read(asked)?).map_err(|_| Trouble::Network)
    }

    pub(super) fn list<T: DeserializeOwned>(
        &self,
        asked: &impl Asked,
    ) -> Result<Listed<T>, Trouble> {
        Listed::read(self.source.site(), &self.read(asked)?).ok_or(Trouble::Network)
    }

    /// What the repository is.
    pub(super) fn about(&self) -> Result<About, Trouble> {
        if self.source.site() == Site::Git {
            let refs = self.read(&Question::About)?;
            return About::from_refs(&self.source, &refs).ok_or(Trouble::Missing);
        }
        let record = self.one(&Question::About)?;
        About::read(&self.source, record).ok_or(Trouble::Network)
    }

    /// One unit of patience between two tries.
    pub(super) const fn patience(&self) -> std::time::Duration {
        self.outside.patience()
    }

    /// The code as a bundle, or `None` of an empty repository.
    pub(super) fn code(&self) -> Result<Option<Stdio>, Trouble> {
        let (answer, bundle) = self.outside.code(&Ask::Code {
            source: self.source.clone(),
            token: self.token.clone(),
        });
        match answer.status() {
            200 => Ok(Some(bundle)),
            204 => Ok(None),
            _ => {
                tracing::warn!(why = %answer.error(), "the code of an import did not come");
                Err(Trouble::Network)
            }
        }
    }
}
