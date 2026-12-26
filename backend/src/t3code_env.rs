//! One T3 Code environment call: the box's `/api/t3code/*` routes ask the
//! edge's `/t3code/env`, which runs it on a T3 Code machine.

mod edge;
mod wire;

use serde_json::{json, Value};
use wire::ReplyAnswer;

pub(crate) use edge::T3EnvError;

/// The T3 Code environment operations the box's routes offer.
pub(crate) struct T3Env;

impl T3Env {
    /// Run a command.
    pub(crate) fn exec(body: &[u8]) -> Result<Value, T3EnvError> {
        let body = Self::parse(body)?;
        let command = body.command().as_deref().ok_or_else(Self::missing)?;
        let timeout = body.timeout_secs();
        let ask = json!({
            "op": "exec",
            "command": command,
            "args": body.args(),
            "cwd": body.cwd(),
            "timeout_secs": timeout,
        });
        let wait = timeout.unwrap_or(30).clamp(1, 120) + 20;
        let (host, answer) = Self::unpack(edge::T3EnvEdge::post(
            body.host().as_deref(),
            body.key().as_deref(),
            &ask,
            wait,
        )?)?;
        match answer {
            ReplyAnswer::Exec {
                exit_code,
                signal,
                stdout,
                stderr,
                timed_out,
                truncated,
            } => Ok(json!({
                "box": host,
                "exitCode": exit_code,
                "signal": signal,
                "stdout": stdout,
                "stderr": stderr,
                "timedOut": timed_out,
                "truncated": truncated,
            })),
            _ => Err(edge::T3EnvEdge::misplaced()),
        }
    }

    /// Read part of a file.
    pub(crate) fn read_file(body: &[u8]) -> Result<Value, T3EnvError> {
        let body = Self::parse(body)?;
        let path = body.path().as_deref().ok_or_else(Self::missing)?;
        let ask = json!({
            "op": "read_file",
            "path": path,
            "offset": body.offset(),
            "limit": body.limit(),
        });
        let (host, answer) = Self::unpack(edge::T3EnvEdge::post(
            body.host().as_deref(),
            body.key().as_deref(),
            &ask,
            30,
        )?)?;
        match answer {
            ReplyAnswer::ReadFile {
                content,
                size,
                offset,
                truncated,
            } => Ok(json!({
                "box": host,
                "content": content,
                "size": size,
                "offset": offset,
                "truncated": truncated,
            })),
            _ => Err(edge::T3EnvEdge::misplaced()),
        }
    }

    /// Write a file.
    pub(crate) fn write_file(body: &[u8]) -> Result<Value, T3EnvError> {
        let body = Self::parse(body)?;
        let path = body.path().as_deref().ok_or_else(Self::missing)?;
        let content = body.content().as_deref().ok_or_else(Self::missing)?;
        let ask = json!({
            "op": "write_file",
            "path": path,
            "content": content,
            "create_dirs": body.create_dirs(),
        });
        let (host, answer) = Self::unpack(edge::T3EnvEdge::post(
            body.host().as_deref(),
            body.key().as_deref(),
            &ask,
            30,
        )?)?;
        match answer {
            ReplyAnswer::WriteFile { bytes } => Ok(json!({"box": host, "bytes": bytes})),
            _ => Err(edge::T3EnvEdge::misplaced()),
        }
    }

    /// List a directory.
    pub(crate) fn files(body: &[u8]) -> Result<Value, T3EnvError> {
        let body = Self::parse(body)?;
        let path = body.path().as_deref().ok_or_else(Self::missing)?;
        let ask = json!({"op": "list_dir", "path": path});
        let (host, answer) = Self::unpack(edge::T3EnvEdge::post(
            body.host().as_deref(),
            body.key().as_deref(),
            &ask,
            30,
        )?)?;
        match answer {
            ReplyAnswer::ListDir { entries, truncated } => {
                Ok(json!({"box": host, "entries": entries, "truncated": truncated}))
            }
            _ => Err(edge::T3EnvEdge::misplaced()),
        }
    }

    fn parse(body: &[u8]) -> Result<wire::Body, T3EnvError> {
        serde_json::from_slice(body).map_err(|_| Self::missing())
    }

    fn missing() -> T3EnvError {
        T3EnvError::new(400, "the request body is missing a required field")
    }

    fn unpack(reply: wire::Reply) -> Result<(String, ReplyAnswer), T3EnvError> {
        let (host, answer) = reply.into_parts();
        match answer {
            ReplyAnswer::Error { message } => Err(T3EnvError::new(400, message)),
            answer => Ok((host, answer)),
        }
    }
}
