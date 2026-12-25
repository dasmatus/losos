//! The mesh's folder as one sync sees it: the newest copy whose signature
//! holds, the copies whose signature does not (with why), and what stops a
//! take of the newest.

use super::super::Losos;
use crate::autoprovision::{Mark, Mesh, SignedCopy};
use crate::mesh_folder::MeshCopy;
use crate::mesh_sign::{Fault, Held, Seal, Signed};

/// Every box's copy, sorted by what its signature says.
#[derive(losos_fields::Fields)]
#[fields(get(best))]
pub(super) struct Head {
    /// The newest copy that verifies, with its sha and its signature.
    best: Option<(MeshCopy, String, Signed)>,
    /// The copies that differ from this box's text and do not verify.
    refused: Vec<(String, Fault)>,
}

impl Head {
    pub(super) fn gather<L: Losos>(l: &mut L, mesh: &Mesh, local: &str) -> anyhow::Result<Self> {
        let copies = l.mesh_copies(mesh)?;
        let mut trusted = mesh.trusted().clone();
        trusted.extend(l.mesh_key()?.map(|k| k.public()));
        let own =
            |c: &MeshCopy| *c.box_name() == *mesh.box_name() && c.text().trim() != local.trim();
        let copies = copies.into_iter().filter(|c| !own(c)).collect();
        Ok(Self::sort(copies, &trusted, local))
    }

    /// The newest verified copy wins, by signed time and then box name, so
    /// every box picks the same one. A copy that does not verify never
    /// hides one that does. (This box's own copy, once its text moved on,
    /// was left out by the caller: it is no longer this box's word.)
    pub(super) fn sort(copies: Vec<MeshCopy>, trusted: &[String], local: &str) -> Self {
        let mut best: Option<(MeshCopy, String, Signed)> = None;
        let mut refused = Vec::new();
        for copy in copies {
            match Seal::verify(copy.seal().as_deref(), copy.text(), trusted) {
                Ok(signed) => {
                    let newer = best.as_ref().is_none_or(|(c, _, s)| {
                        (signed.at(), copy.box_name()) > (s.at(), c.box_name())
                    });
                    if newer {
                        let sha = copy.sha();
                        best = Some((copy, sha, signed));
                    }
                }
                Err(fault) if copy.text().trim() != local.trim() => {
                    refused.push((copy.box_name().clone(), fault));
                }
                Err(_) => {}
            }
        }
        Self { best, refused }
    }

    /// What [`crate::autoprovision::MeshPlan::decide`] compares.
    pub(super) fn remote(&self) -> Option<SignedCopy<'_>> {
        self.best.as_ref().map(|(copy, sha, signed)| {
            SignedCopy::build()
                .text(copy.text())
                .sha(sha)
                .at(signed.at())
                .done()
        })
    }

    /// Why each copy that does not verify was left alone, in one sentence.
    pub(super) fn refusal(&self) -> Option<String> {
        (!self.refused.is_empty()).then(|| {
            self.refused
                .iter()
                .map(|(box_name, fault)| format!("the copy of {box_name}: {fault}"))
                .collect::<Vec<_>>()
                .join("; ")
        })
    }

    /// Everything that stops a take of the newest copy over `local`, or the
    /// signature that allows it.
    pub(super) fn check_take(
        &self,
        local: &str,
        now: i64,
        mark: Option<&Mark>,
    ) -> Result<Signed, String> {
        let Some((copy, _, signed)) = &self.best else {
            return Err("the mesh's folder holds no signed copy".to_string());
        };
        signed.check_time(now, mark.and_then(Mark::at))?;
        if let Some(key) = Held::first_change(local, copy.text()) {
            return Err(format!(
                "it changes losos.{key}, which only this box's owner sets here, never the mesh"
            ));
        }
        Ok(signed.clone())
    }
}
