//! The host a flake URL is fetched from.

use alloc::string::{String, ToString};

/// Where the flake is cloned from, as `LOSOS_FLAKE_URL` spells it.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(names(value), new)]
pub struct FlakeUrl<'text>(&'text str);

impl FlakeUrl<'_> {
    /// The host to wait for, or `None` for a local path.
    ///
    /// Covers `https://…`, `git+https://…`, `ssh://user@host/…` and
    /// scp-style `user@host:path`.
    #[must_use]
    pub fn host(self) -> Option<String> {
        let url = self.0.strip_prefix("git+").unwrap_or(self.0);
        let rest = match url.split_once("://") {
            Some(("file", _)) => return None,
            Some((_, rest)) => rest,
            // scp-style `git@host:owner/repo`; a bare path has no `:` before `/`.
            None => {
                let (head, _) = url.split_once(':')?;
                if head.contains('/') {
                    return None;
                }
                head
            }
        };
        let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
        let host = authority.rsplit('@').next().unwrap_or(authority);
        let host = match host.rsplit_once(':') {
            Some((name, port)) if port.chars().all(|digit| digit.is_ascii_digit()) => name,
            _ => host,
        };
        (!host.is_empty()).then(|| host.to_string())
    }
}

#[cfg(test)]
mod tests;
