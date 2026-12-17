//! The mesh mirror's head as one sync sees it, and what stops a take of it.

use super::super::Losos;
use crate::autoprovision::{Mark, Mesh, BRANCH, OVERRIDES_PATH};
use crate::mesh_sign::{Fault, Held, Seal, Signed};

/// The mirror head as fetched: its sha, its text, and what its signature says.
pub(super) struct Head {
    pub(super) sha: Option<String>,
    pub(super) text: Option<String>,
    pub(super) signed: Option<Result<Signed, Fault>>,
}

impl Head {
    pub(super) fn fetch<L: Losos>(l: &mut L, mesh: &Mesh) -> anyhow::Result<Self> {
        let sha = l.mesh_fetch(&mesh.url, BRANCH)?;
        let Some(head) = sha.as_deref() else {
            return Ok(Self {
                sha,
                text: None,
                signed: None,
            });
        };
        let text = l.config_show(head, OVERRIDES_PATH)?;
        let seal = l.config_show(head, Seal::path())?;
        let mut trusted = mesh.trusted.clone();
        trusted.extend(l.mesh_key()?.map(|k| k.public()));
        let signed = text
            .as_deref()
            .map(|t| Seal::verify(seal.as_deref(), t, &trusted));
        Ok(Self { sha, text, signed })
    }

    /// The signed time, or 0 (loses every clash) when it did not verify.
    pub(super) fn at(&self) -> i64 {
        match &self.signed {
            Some(Ok(signed)) => signed.at,
            _ => 0,
        }
    }

    /// Everything that stops a take of `self.text` over `local`, or the
    /// signature that allows it.
    pub(super) fn check_take(
        &self,
        local: &str,
        now: i64,
        mark: Option<&Mark>,
    ) -> Result<Signed, String> {
        let signed = match &self.signed {
            Some(Ok(signed)) => signed.clone(),
            Some(Err(fault)) => return Err(fault.to_string()),
            None => return Err(format!("the mirror's head has no {OVERRIDES_PATH}")),
        };
        signed.check_time(now, mark.and_then(|m| m.at))?;
        if let Some(key) = Held::first_change(local, self.text.as_deref().unwrap_or_default()) {
            return Err(format!(
                "it changes losos.{key}, which only this box's owner sets here, never the mesh"
            ));
        }
        Ok(signed)
    }
}
