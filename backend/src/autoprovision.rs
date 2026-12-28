//! autoprovision: the installer for machines the mesh netboots, and the
//! configuration sync across the local mesh. The rules are
//! `losos-state-core`'s; here is what the modules and `losos-ctl provision`
//! pass on through the environment and the installer's disk.

pub use losos_state_core::autoprovision::{
    BoxName, Mark, Mesh, MeshPlan, MirrorPath, Record, RemoteHeads, SignedCopy, Stage,
};

/// The variables the medium's and the box's modules set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshVar {
    /// The Git mirror a netbooted machine provisions from.
    MirrorUrl,
    /// The box's name in the mesh (`losos.autoprovision.box`).
    BoxName,
    /// The keys a take must be signed with
    /// (`losos.autoprovision.trustedKeys`), besides the box's own.
    TrustedKeys,
    /// The control socket of this box's losos-hivemind.
    Hivemind,
    /// Where the mirror's configuration is staged. `losos-ctl provision`
    /// sets it before the install half takes over.
    Stage,
}

impl MeshVar {
    /// The variable's name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::MirrorUrl => "LOSOS_MESH_CONFIG_URL",
            Self::BoxName => "LOSOS_MESH_CONFIG_BOX",
            Self::TrustedKeys => "LOSOS_MESH_TRUSTED_KEYS",
            Self::Hivemind => "LOSOS_MESH_HIVEMIND",
            Self::Stage => "LOSOS_PROVISION_STAGE",
        }
    }

    /// Its value, `None` when it is unset.
    #[must_use]
    pub fn value(self) -> Option<String> {
        std::env::var(self.name()).ok()
    }
}

/// What the provision driver leaves for the install plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StagePath {
    /// The directory itself. The medium has a writable `/run`.
    Dir,
    /// The mesh's shared settings, in the directory.
    Overrides,
    /// Which mirror and box, in the directory, so a provision whose install
    /// never finished can still be told apart.
    Info,
}

impl StagePath {
    /// The path; the files' are relative to the directory.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Dir => "/run/losos-provision",
            Self::Overrides => "overrides.nix",
            Self::Info => "box.json",
        }
    }
}

/// The mesh this daemon syncs with.
pub(crate) struct MeshEnv;

impl MeshEnv {
    /// `None` when the box keeps no mesh's configuration.
    pub(crate) fn read() -> Option<Mesh> {
        let mut mesh = Mesh::mesh_from(
            MeshVar::Hivemind.value().as_deref(),
            MeshVar::BoxName.value().as_deref(),
        )?;
        mesh.set_trusted(Mesh::keys_from(MeshVar::TrustedKeys.value().as_deref()));
        Some(mesh)
    }
}
