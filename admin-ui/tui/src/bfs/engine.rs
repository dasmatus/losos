//! Finding a container engine, and what it is told.

use super::{attr, CONTAINER_SCRIPT, ENGINES};
use crate::bfs::STORE_VOLUME;

/// Finding a container engine, and what it is told.
pub struct Engine;

impl Engine {
    /// The engine to use: `LOSOS_BFS_ENGINE` when set, else the first of
    /// [`ENGINES`] found on `path` (a `PATH` value).
    #[must_use]
    pub fn find_engine(forced: Option<&str>, path: Option<&str>) -> Option<String> {
        if let Some(f) = forced.filter(|f| !f.trim().is_empty()) {
            return Some(f.to_string());
        }
        let path = path?;
        ENGINES.iter().find_map(|name| {
            std::env::split_paths(path)
                .map(|dir| dir.join(name))
                .find(|p| p.is_file())
                .map(|p| p.display().to_string())
        })
    }

    /// The engine's arguments, without its name: one throwaway container of
    /// `image` with the store volume, `out_dir` at `/out`, and a local flake
    /// (`local_src`, absolute) read-only at `/src`.
    #[must_use]
    pub fn container_args(
        image: &str,
        edge: bool,
        flake: &str,
        local_src: Option<&str>,
        out_dir: &str,
    ) -> Vec<String> {
        let mut args: Vec<String> = ["run", "--rm", "-v"]
            .iter()
            .map(|s| (*s).to_string())
            .collect();
        args.push(format!("{STORE_VOLUME}:/nix"));
        args.push("-v".to_string());
        args.push(format!("{out_dir}:/out:Z"));
        let flake = match local_src {
            Some(src) => {
                args.push("-v".to_string());
                args.push(format!("{src}:/src:ro,Z"));
                "path:/src".to_string()
            }
            None => flake.to_string(),
        };
        args.extend([
            image.to_string(),
            "sh".to_string(),
            "-c".to_string(),
            CONTAINER_SCRIPT.to_string(),
            "bfs".to_string(),
            format!("{flake}#{}", attr(edge)),
        ]);
        args
    }
}
