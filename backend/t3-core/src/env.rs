//! Bounded requests for working in the machine directly.

use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use crate::{Broken, FilePath};

/// The numbers the environment operations keep to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvLimit {
    /// Longest command string.
    Command,
    /// Longest argument.
    Arg,
    /// Most arguments.
    Args,
    /// Most bytes kept of each output stream.
    Output,
    /// Most bytes read from a file.
    Read,
    /// Most bytes written to a file.
    Write,
    /// Most directory entries listed.
    Entries,
    /// Timeout when none is asked for.
    DefaultTimeoutSecs,
    /// Longest timeout.
    MaxTimeoutSecs,
}

impl EnvLimit {
    /// The number.
    #[must_use]
    pub const fn value(self) -> usize {
        match self {
            Self::Command | Self::Arg => 16_384,
            Self::Args => 128,
            Self::Output | Self::Read => 262_144,
            Self::Write => 524_288,
            Self::Entries => 500,
            Self::DefaultTimeoutSecs => 30,
            Self::MaxTimeoutSecs => 120,
        }
    }
}

/// What the edge asks the machine's environment to do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum EnvAsk {
    /// Run a command.
    Exec {
        command: String,
        args: Option<Vec<String>>,
        cwd: Option<String>,
        timeout_secs: Option<u32>,
    },
    /// Read part of a file.
    ReadFile {
        path: String,
        offset: Option<u64>,
        limit: Option<u32>,
    },
    /// Write a file.
    WriteFile {
        path: String,
        content: String,
        create_dirs: Option<bool>,
    },
    /// List a directory.
    ListDir { path: String },
}

impl EnvAsk {
    /// Check sizes, arguments and paths.
    ///
    /// # Errors
    /// A field is empty or too long, or a path is not clean.
    pub fn validate(&self) -> Result<(), Broken> {
        match self {
            Self::Exec {
                command, args, cwd, ..
            } => {
                if command.is_empty() {
                    return Err(Broken::Unreadable);
                }
                if command.len() > EnvLimit::Command.value() {
                    return Err(Broken::TooLong);
                }
                if let Some(args) = args {
                    if args.len() > EnvLimit::Args.value()
                        || args.iter().any(|arg| arg.len() > EnvLimit::Arg.value())
                    {
                        return Err(Broken::TooLong);
                    }
                }
                if let Some(cwd) = cwd {
                    FilePath::new(cwd.as_bytes())?;
                }
                Ok(())
            }
            Self::ReadFile { path, .. } | Self::ListDir { path } => {
                FilePath::new(path.as_bytes())?;
                Ok(())
            }
            Self::WriteFile { path, content, .. } => {
                FilePath::new(path.as_bytes())?;
                if content.len() > EnvLimit::Write.value() {
                    return Err(Broken::TooLong);
                }
                Ok(())
            }
        }
    }

    /// The serialized ask, after checking it.
    ///
    /// # Errors
    /// It is invalid or does not serialize.
    pub fn pack(&self) -> Result<Vec<u8>, Broken> {
        self.validate()?;
        serde_json::to_vec(self).map_err(|_| Broken::Unreadable)
    }

    /// Read an ask and check it.
    ///
    /// # Errors
    /// It does not read or is invalid.
    pub fn unpack(body: &[u8]) -> Result<Self, Broken> {
        let ask: Self = serde_json::from_slice(body).map_err(|_| Broken::Unreadable)?;
        ask.validate()?;
        Ok(ask)
    }

    /// How long the operation may take, in seconds.
    #[must_use]
    pub fn timeout_secs(&self) -> u32 {
        let default = EnvLimit::DefaultTimeoutSecs.value();
        let asked = match self {
            Self::Exec { timeout_secs, .. } => timeout_secs.map_or(default, |seconds| {
                usize::try_from(seconds).unwrap_or(usize::MAX)
            }),
            _ => default,
        };
        let clamped = asked.clamp(1, EnvLimit::MaxTimeoutSecs.value());
        u32::try_from(clamped).unwrap_or(u32::MAX)
    }
}
