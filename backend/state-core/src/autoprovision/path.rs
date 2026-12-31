//! What lies where in the mesh's folder.

/// The fixed names in a box's copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshPath {
    /// The mesh's settings, at the same path as in the box's own tree.
    Overrides,
}

impl MeshPath {
    /// The path, relative to the copy.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Overrides => "modules/overrides.nix",
        }
    }
}
