//! `serve`'s flags about T3 Code, and the box's `t3code-secret`.

use miette::{miette, Result};

use super::{arg, parse_range, req};
use crate::t3code::{Secret, T3Opts};

impl T3Opts {
    /// Off unless `--t3code-socket` is given.
    pub(super) fn parse(args: &[String]) -> Result<Option<Self>> {
        let Some(socket) = arg(args, "--t3code-socket") else {
            return Ok(None);
        };
        let boxes = req(args, "--t3code-boxes")?.split(',');
        let ports = arg(args, "--t3code-port-range").unwrap_or("26000-26999");
        Self::new(
            socket.into(),
            boxes.map(|id| id.trim().to_string()).collect(),
            parse_range(ports)?,
            arg(args, "--t3code-status-file").map(Into::into),
        )
        .map(Some)
    }
}

/// `t3code-secret --token-file FILE`: prints what a box hands its worker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct T3SecretOpts {
    token_file: String,
}

impl T3SecretOpts {
    pub(super) fn parse(args: &[String]) -> Result<Self> {
        Ok(Self {
            token_file: req(args, "--token-file")?.to_string(),
        })
    }

    /// # Errors
    /// The token file cannot be read or is empty.
    pub fn secret(&self) -> Result<Secret> {
        let file = &self.token_file;
        let token = std::fs::read_to_string(file).map_err(|why| miette!("{file}: {why}"))?;
        Secret::of_token(&token).map_err(|_| miette!("{file} is empty"))
    }
}
