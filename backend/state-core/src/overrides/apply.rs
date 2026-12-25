//! The gate an Apply passes before it overwrites the file.

use super::value::Raw;
use super::{Body, HostName, Overrides, ShapeError, TimeOfDay};

impl<'a> Overrides<'a> {
    /// The body, once it may be written: `nixos-rebuild` evaluates it as
    /// root. The order and the sentences are part of the HTTP contract.
    ///
    /// # Errors
    /// When the body is refused, in a sentence for the owner.
    pub fn check_apply(self) -> Result<&'a str, &'static str> {
        if self.0.trim().is_empty() {
            return Err("empty nix config");
        }
        if !self.0.contains("losos.") {
            return Err("nix config must reference losos.* options");
        }
        if !self.0.contains('{') {
            return Err("nix config must be a module body (missing '{')");
        }
        Body::new(self.0)
            .check_shape()
            .map_err(ShapeError::message)?;
        self.check_host_name()?;
        self.check_time(
            "cluster.computeWindow.start",
            "computeWindowStart must be HH:MM, 00:00-23:59",
        )?;
        self.check_time(
            "cluster.computeWindow.end",
            "computeWindowEnd must be HH:MM, 00:00-23:59",
        )?;
        Ok(self.0)
    }

    fn check_host_name(self) -> Result<(), &'static str> {
        let Some(raw) = self.lookup("hostName") else {
            return Ok(());
        };
        let name = Raw::new(&raw).unquoted();
        // The name's own rule excludes `$` too; this says what is wrong.
        if name.contains("${") {
            return Err("hostName must not contain Nix interpolation");
        }
        if !HostName::is_valid(name) {
            return Err(
                "hostName must be 1-63 chars, alphanumeric at both ends, hyphens allowed between",
            );
        }
        Ok(())
    }

    fn check_time(self, key: &str, sentence: &'static str) -> Result<(), &'static str> {
        match self.lookup(key) {
            Some(raw) if !TimeOfDay::is_valid(Raw::new(&raw).unquoted()) => Err(sentence),
            _ => Ok(()),
        }
    }
}
