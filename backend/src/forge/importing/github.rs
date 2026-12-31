//! GitHub, as an import asks it.

use crate::forge::Outside;
use losos_forge_core::github::{Listed, Page, Source, Trouble};
use losos_forge_core::outside::Ask;
use serde::de::DeserializeOwned;
use std::process::Stdio;

/// One repository there.
#[derive(losos_fields::Fields)]
#[fields(get(source), new)]
pub(super) struct Github {
    outside: Outside,
    source: Source,
    /// Kept in memory while the import runs, and nowhere else.
    token: Option<String>,
}

impl Github {
    fn read(&self, page: Page<'_>) -> Result<Vec<u8>, Trouble> {
        let answer = self.outside.ask(&Ask::Github {
            path: page.path(&self.source),
            token: self.token.clone(),
        });
        let Some(trouble) = Trouble::of(&answer) else {
            return Ok(answer.body().clone());
        };
        tracing::warn!(
            status = answer.status(),
            why = %answer.error(),
            "GitHub did not answer a question of an import"
        );
        Err(trouble)
    }

    pub(super) fn one<T: DeserializeOwned>(&self, page: Page<'_>) -> Result<T, Trouble> {
        serde_json::from_slice(&self.read(page)?).map_err(|_| Trouble::Network)
    }

    pub(super) fn list<T: DeserializeOwned>(&self, page: Page<'_>) -> Result<Listed<T>, Trouble> {
        Listed::read(&self.read(page)?).ok_or(Trouble::Network)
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
