//! The name a box joins the mesh under, read from its `overrides.nix`.

use alloc::string::{String, ToString};

use losos_state_core::overrides::Overrides;

/// The host names boxes ship with, which name no box in particular.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StockName {
    /// `losos.hostName`'s default.
    Current,
    /// The default before that. Many boxes still carry it in their
    /// `overrides.nix`, so the mesh refuses it the same way.
    Legacy,
}

impl StockName {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            StockName::Current => "losos",
            StockName::Legacy => "mattbox",
        }
    }

    /// Whether `name` is one of them.
    #[must_use]
    pub fn is(name: &str) -> bool {
        name == StockName::Current.as_str() || name == StockName::Legacy.as_str()
    }
}

/// Refused: an `overrides.nix` that has the box join the mesh under a name
/// the edge cannot enrol. This is the assertion of `modules/cluster.nix`,
/// checked at Apply so the owner reads the reason on the pane instead of in
/// a rebuild that fails before it builds anything.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MeshNotReady {
    /// The node name is empty or a [`StockName`], which the edge refuses for
    /// the second box that joins.
    #[error(
        "joining the mesh needs a name of this box's own: every box starts as \
         \"{}\", and the edge turns away a second box by the same name. \
         Rename it in Network first",
        StockName::Current.as_str()
    )]
    StockName,
}

/// The mesh name in an `overrides.nix`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeshName;

impl MeshName {
    /// The name as `modules/options.nix` derives it:
    /// `losos.cluster.nodeName`, else `losos.edgeGateway.applianceId` (or the
    /// retired `losos.proxy.applianceId`), else `losos.hostName`.
    #[must_use]
    pub fn of(text: &str) -> String {
        let file = Overrides::new(text);
        let unquote = |value: String| value.trim().trim_matches('"').to_string();
        file.lookup("cluster.nodeName")
            .or_else(|| file.lookup("edgeGateway.applianceId"))
            .or_else(|| file.lookup("proxy.applianceId"))
            .or_else(|| file.lookup("hostName"))
            .map_or_else(|| StockName::Current.as_str().to_string(), unquote)
    }

    /// The mesh half of an Apply: `Ok` unless `text` joins the mesh under a
    /// name the edge cannot enrol.
    ///
    /// # Errors
    /// [`MeshNotReady::StockName`].
    pub fn check(text: &str) -> Result<(), MeshNotReady> {
        if !Overrides::new(text).settings().cluster_enable().on() {
            return Ok(());
        }
        let name = Self::of(text);
        if name.is_empty() || StockName::is(&name) {
            return Err(MeshNotReady::StockName);
        }
        Ok(())
    }
}
