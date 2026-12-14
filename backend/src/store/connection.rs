//! Where lososd reads the connection gate from on a box.

use std::path::PathBuf;

/// The connection gate from the files `drive_edge_path` writes, at the paths
/// the unit names (`LOSOS_EDGE_PATH_FILE`, `LOSOS_EDGE_NONE_FILE`) or the
/// crate's defaults.
pub fn read_connection_gate() -> losos_gate::Gate {
    let path = std::env::var("LOSOS_EDGE_PATH_FILE")
        .ok()
        .filter(|v| !v.is_empty())
        .map_or_else(|| PathBuf::from(losos_gate::PATH_FILE), PathBuf::from);
    let none = std::env::var("LOSOS_EDGE_NONE_FILE")
        .ok()
        .filter(|v| !v.is_empty())
        .map_or_else(|| PathBuf::from(losos_gate::NONE_FILE), PathBuf::from);
    let text = std::fs::read_to_string(&path).ok();
    losos_gate::gate(text.as_deref(), none.exists())
}
