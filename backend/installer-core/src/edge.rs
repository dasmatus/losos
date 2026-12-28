//! Which edge an install names in `install-target.nix`: none on a stock
//! medium, "no edge at all" with `--edgeless`, or the one a medium carries
//! (`nixosConfigurations.iso-demo`).

use alloc::format;
use alloc::string::{String, ToString};

/// What `install-target.nix` says about the box's edge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EdgeChoice {
    /// Nothing: the box finds an edge on its own network.
    Found,
    /// `losos.edgeless = true;`, so every later rebuild keeps it.
    Edgeless,
    /// A default for `losos.edgeGateway.registrarUrl`.
    Named(String),
}

impl EdgeChoice {
    /// The choice for an install with these flags and the edge its medium
    /// names. A typed `--edgeless` outranks the medium.
    ///
    /// # Errors
    /// The medium's edge is not an http(s) address of plain characters.
    pub fn of(edgeless: bool, official_edge: Option<&str>) -> Result<Self, String> {
        match official_edge {
            _ if edgeless => Ok(Self::Edgeless),
            None => Ok(Self::Found),
            Some(url) if Self::usable(url) => Ok(Self::Named(url.to_string())),
            Some(url) => Err(format!(
                "the medium's edge {url:?} is not an http(s) address"
            )),
        }
    }

    fn usable(url: &str) -> bool {
        url.strip_prefix("https://")
            .or_else(|| url.strip_prefix("http://"))
            .is_some_and(|rest| {
                !rest.is_empty()
                    && rest.chars().all(|letter| {
                        letter.is_ascii_alphanumeric()
                            || matches!(letter, '.' | '-' | '_' | ':' | '/')
                    })
            })
    }

    /// The target with this choice as its last setting. A stock medium's
    /// file stays byte for byte the one the installer VM test asserts.
    #[must_use]
    pub fn mark(&self, target: &str) -> String {
        let body = target.strip_suffix("}\n").unwrap_or(target);
        match self {
            Self::Found => target.to_string(),
            Self::Edgeless => format!(
                "{body}  # Installed from the edgeless medium (modules/edgeless.nix).\n  losos.edgeless = true;\n}}\n"
            ),
            Self::Named(url) => {
                let body = body.replacen("{ ... }:", "{ lib, ... }:", 1);
                format!(
                    "{body}  # The edge the install medium named. A default: the settings outrank it.\n  losos.edgeGateway.registrarUrl = lib.mkDefault \"{url}\";\n}}\n"
                )
            }
        }
    }
}

#[cfg(test)]
mod tests;
