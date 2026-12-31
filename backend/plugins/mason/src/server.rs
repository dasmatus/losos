//! The language servers that run in a browser, and what makes each one do so.

use crate::Package;
use alloc::string::String;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Server {
    /// Built by LosOS (`nix/rust-analyzer-web`): Mason has programs only.
    RustAnalyzer,
    /// The TypeScript compiler, which Mason installs beside this server and
    /// which holds all it knows.
    TypeScript,
    /// Its authors' own build for browsers, of the version Mason names.
    Basedpyright,
}

impl Server {
    #[must_use]
    pub fn all() -> [Server; 3] {
        [
            Server::RustAnalyzer,
            Server::TypeScript,
            Server::Basedpyright,
        ]
    }

    /// Its name in Mason's registry.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Server::RustAnalyzer => "rust-analyzer",
            Server::TypeScript => "typescript-language-server",
            Server::Basedpyright => "basedpyright",
        }
    }

    #[must_use]
    pub fn read(name: &str) -> Option<Server> {
        Self::all().into_iter().find(|server| server.name() == name)
    }

    /// The npm package a browser runs for what Mason says of the server, and
    /// its version. `None` when Mason stopped naming one, or for ours.
    #[must_use]
    pub fn from_npm(self, package: &Package) -> Option<(&'static str, String)> {
        match self {
            Server::RustAnalyzer => None,
            Server::TypeScript => {
                let extra = package.extra().iter();
                let mut versions = extra.filter_map(|extra| extra.strip_prefix("typescript@"));
                Some(("typescript", versions.next()?.into()))
            }
            Server::Basedpyright => Some(("browser-basedpyright", package.version().clone())),
        }
    }
}

#[cfg(test)]
mod tests;
