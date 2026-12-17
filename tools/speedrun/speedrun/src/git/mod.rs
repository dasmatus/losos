//! Git compatibility through git's own fast-export and fast-import streams:
//! history survives, hashes do not. A branch is a workspace; the map lives
//! in `.speedrun/git-map`. Files: `run` calls git, `names` keeps the map;
//! `feed`, `importer`, `changes`, `import`, `land` bring history in; `topo`,
//! `stream`, `export`, `push` send it out.

mod changes;
mod emit;
mod export;
mod feed;
mod import;
mod importer;
mod land;
mod names;
mod push;
mod run;
mod stream;
mod topo;

pub(crate) use emit::*;
pub(crate) use names::*;
pub(crate) use run::*;
