//! Doing in the machine what the edge asks its environment to do.

use std::path::PathBuf;

use losos_t3_core::{EnvAnswer, EnvAsk, FilePath};

use crate::home::Home;

pub(crate) struct EnvRunner;

impl EnvRunner {
    pub(crate) async fn run(ask: &EnvAsk, home: &Home) -> EnvAnswer {
        if let Err(error) = ask.validate() {
            return Self::failed(error.to_string());
        }
        match ask {
            EnvAsk::Exec {
                command, args, cwd, ..
            } => {
                let timeout = ask.timeout_secs();
                Self::exec(command, args.as_deref(), cwd.as_deref(), timeout, home).await
            }
            EnvAsk::ReadFile {
                path,
                offset,
                limit,
            } => Self::read_file(home, path, *offset, *limit).await,
            EnvAsk::WriteFile {
                path,
                content,
                create_dirs,
            } => Self::write_file(home, path, content, *create_dirs).await,
            EnvAsk::ListDir { path } => Self::list_dir(home, path).await,
        }
    }

    pub(super) fn failed(message: impl Into<String>) -> EnvAnswer {
        EnvAnswer::Error {
            message: message.into(),
        }
    }

    pub(super) fn place(home: &Home, path: &str) -> Result<PathBuf, EnvAnswer> {
        FilePath::new(path.as_bytes())
            .map(|path| home.place(&path))
            .map_err(|error| Self::failed(error.to_string()))
    }
}

#[cfg(test)]
#[path = "env_tests.rs"]
mod tests;
