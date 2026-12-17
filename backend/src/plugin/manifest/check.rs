//! Each raw manifest entry checked and turned into the grant it names.

use super::{
    check_program, expand, is_clean_path, is_route_pattern, Env, ExecRule, FileRoot, RawExec,
    RawFileRoot, RawRoute, RawUnits, Route, Units, DEFAULT_MAX_BODY, MAX_BODY_CEILING,
};
use anyhow::bail;

impl RawRoute {
    /// The route, or why the manifest may not list it.
    pub(super) fn checked(self) -> anyhow::Result<Route> {
        let method = self.method.to_ascii_uppercase();
        if !matches!(method.as_str(), "GET" | "POST" | "PUT" | "DELETE" | "PATCH") {
            bail!("route {} {}: unknown method", self.method, self.path);
        }
        if !(self.path.starts_with("/api/") || self.path.starts_with("/internal/"))
            || !is_route_pattern(&self.path)
        {
            bail!(
                "route {}: not an /api/ or /internal/ path pattern",
                self.path
            );
        }
        let max_body = self.max_body.unwrap_or(DEFAULT_MAX_BODY);
        if max_body > MAX_BODY_CEILING {
            bail!("route {}: maxBody is over {MAX_BODY_CEILING}", self.path);
        }
        if self.unguarded && method != "GET" {
            bail!("route {method} {}: only a GET may be unguarded", self.path);
        }
        Ok(Route {
            method,
            path: self.path,
            max_body,
            unguarded: self.unguarded,
        })
    }
}

impl RawFileRoot {
    /// The file root, `None` when it expands to nothing.
    pub(super) fn checked(self, env: Env<'_>) -> anyhow::Result<Option<FileRoot>> {
        let path = expand(&self.path, env)?;
        if path.is_empty() {
            return Ok(None);
        }
        if !is_clean_path(&path) {
            bail!("file root {path:?} is not a clean absolute path");
        }
        if path.split('/').filter(|part| !part.is_empty()).count() < 2 {
            bail!("file root {path:?} is too close to /");
        }
        Ok(Some(FileRoot {
            path,
            access: self.access,
            chown: self.chown,
        }))
    }
}

impl RawExec {
    /// The program rule, `None` when its program expands to nothing.
    pub(super) fn checked(self, env: Env<'_>) -> anyhow::Result<Option<ExecRule>> {
        let (program, uids) = match self {
            RawExec::Name(name) => (name, Vec::new()),
            RawExec::Rule { program, uids } => (program, uids),
        };
        let program = expand(&program, env)?;
        if program.is_empty() {
            return Ok(None);
        }
        check_program(&program)?;
        Ok(Some(ExecRule { program, uids }))
    }
}

impl RawUnits {
    /// The units grant: a `losos-…-` prefix and the programs they may run.
    pub(super) fn checked(self, env: Env<'_>) -> anyhow::Result<Units> {
        if !self.prefix.starts_with("losos-")
            || !self.prefix.ends_with('-')
            || !self
                .prefix
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        {
            bail!("units prefix {:?} must be losos-…-", self.prefix);
        }
        let mut programs = Vec::new();
        for program in self.programs {
            let program = expand(&program, env)?;
            if program.is_empty() {
                continue;
            }
            check_program(&program)?;
            programs.push(program);
        }
        Ok(Units {
            prefix: self.prefix,
            programs,
        })
    }
}
