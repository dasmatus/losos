//! The commands, one file per family; dispatch runs the one asked for.

use crate::prelude::*;
mod cache_cli;
mod cli;
mod diff;
mod dispatch;
mod log;
mod maint;
mod merge;
mod status;
mod subcommands;
mod workspace;

pub(crate) use cache_cli::*;
pub(crate) use cli::*;
pub(crate) use dispatch::*;
