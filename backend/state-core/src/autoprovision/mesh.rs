//! Which mesh a box keeps its configuration in step with.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// The mesh folder of this box, and the name it writes there under.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, set(trusted), build)]
pub struct Mesh {
    /// The control socket of this box's losos-hivemind, which holds the
    /// mesh's folder.
    control: String,
    /// The name this box takes in the mesh, and what the subject of a sync
    /// push names.
    box_name: String,
    /// The keys whose signature a take accepts, besides the box's own.
    trusted: Vec<String>,
}

impl Mesh {
    /// The mesh the two settings name, or `None` when the control socket is
    /// unset or blank: the box is in no mesh. The name falls back to
    /// `mesh-box`; the module decides the real one.
    #[must_use]
    pub fn mesh_from(control: Option<&str>, box_name: Option<&str>) -> Option<Mesh> {
        let given = |raw: Option<&str>| {
            raw.map(str::trim)
                .filter(|text| !text.is_empty())
                .map(ToString::to_string)
        };
        Some(Mesh {
            control: given(control)?,
            box_name: given(box_name).unwrap_or_else(|| "mesh-box".to_string()),
            trusted: Vec::new(),
        })
    }

    /// A key list as the module and the netboot medium write it: separated
    /// by spaces, commas or newlines, empty entries dropped.
    #[must_use]
    pub fn keys_from(raw: Option<&str>) -> Vec<String> {
        raw.unwrap_or_default()
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter(|key| !key.is_empty())
            .map(ToString::to_string)
            .collect()
    }
}
