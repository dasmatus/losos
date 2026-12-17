//! Every extension trait of the CLI and the core, for `use crate::prelude::*;`.

pub(crate) use crate::cache::{CacheNames, FileKey};
pub(crate) use crate::checkrun::{JobFiles, JobKey, ProgramProbe, ToolVersions};
pub(crate) use crate::git::{BranchNames, FastImportWriter, GitDir, GitIdent, GitStderr, RefNames};
pub(crate) use crate::repo::EpochTime;
pub(crate) use crate::repo::{ChangeWord, RefFile, RepoInit, StatOf, WorkspaceName};
pub(crate) use crate::sync::{CloneRepo, RemoteRefs};
pub(crate) use crate::PrintAll;
pub(crate) use speedrun_core::prelude::*;
