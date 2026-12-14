//! Git backward compatibility through git's own fast-import/export
//! stream format, plus branch↔workspace name mapping.
//!
//! speedrun's store is its own (BLAKE3 ids, chunked blobs); git's is
//! SHA-1 packs. Translating between the two object models directly
//! would mean reimplementing pack delta chains, so import/export go
//! through the stream format git itself defines for exactly this —
//! `git fast-export` in, `git fast-import` out. History (parents,
//! messages, authors, times, file modes) survives; hashes do not,
//! and do not need to.
//!
//! Mapping: a git branch becomes a workspace, and the workspace you
//! are standing in becomes the branch git had checked out — that is
//! what makes a round trip land where it started. The mapping is
//! persisted in `.speedrun/git-map` (`branch<TAB>workspace`) because
//! branch names may contain `/`, which workspace names may not.
//! `sync push-git` exports to a throwaway bare repo and pushes it
//! with git, which is the bridge to LosOS Repos: a push there is what
//! Mesh CI runs on.
//!
//! Files: `run` calls git, `names` keeps the branch map; `feed`,
//! `importer`, `changes`, `import` and `land` bring history in; `topo`,
//! `stream`, `export` and `push` send it out.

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

pub use export::export_git;
pub use import::import_git;
pub use push::push_git;
