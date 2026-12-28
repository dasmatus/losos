//! `uses: losos/nix-build`: which flake output the step builds, and the
//! script that builds it and copies the result out of the store. A
//! `dockerTools` image is one file (`result` is the tarball), so an image
//! comes back ready for `podman load`.

use crate::artifact::Artifact;
use crate::expr::Loose;
use alloc::format;
use alloc::string::{String, ToString};
use serde_json::{Map, Value};

/// What a `with:` of the step may name.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Build {
    installable: String,
    name: String,
}

impl Build {
    /// The step's `with`: `flake` (default `.#default`) and `name`
    /// (default `nix-build`). Either one is refused when the shell could
    /// read it as more than one word or as an option.
    /// # Errors
    /// When either one is refused.
    pub fn from(with: &Map<String, Value>) -> Result<Build, String> {
        let get = |key: &str| with.get(key).map_or_default(Loose::to_text);
        let installable = match get("flake").trim() {
            "" => ".#default".to_string(),
            flake => flake.to_string(),
        };
        let fits = installable
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._#/:+-?=&~@".contains(&byte));
        if !fits || installable.starts_with('-') {
            return Err(format!(
                "{installable} is not a flake output Mesh CI builds"
            ));
        }
        let name = match get("name").trim() {
            "" => "nix-build".to_string(),
            name => name.to_string(),
        };
        if !Artifact::valid_name(&name) {
            return Err(format!("{name} is not an artifact name"));
        }
        Ok(Build { installable, name })
    }

    /// The folder in the workspace the result is copied into.
    #[must_use]
    pub fn folder(&self) -> String {
        format!(".losos-nix/{}", self.name)
    }

    /// The script the container runs: build, then copy the result out of
    /// the store, following its links, so the artifact holds files. A
    /// result that is one file keeps its name without the store hash.
    #[must_use]
    pub fn script(&self) -> String {
        let (out, installable) = (self.folder(), &self.installable);
        format!(
            "set -eu\n\
             rm -rf '{out}' /tmp/losos-nix-result\n\
             mkdir -p '{out}'\n\
             nix --extra-experimental-features 'nix-command flakes' build --print-build-logs \
             --out-link /tmp/losos-nix-result -- '{installable}'\n\
             if [ -d /tmp/losos-nix-result ]; then cp -rL /tmp/losos-nix-result/. '{out}/'; \
             else cp -L /tmp/losos-nix-result \"{out}/$(basename \"$(readlink /tmp/losos-nix-result)\" | cut -d- -f2-)\"; fi\n\
             chmod -R u+w '{out}'\n"
        )
    }
}

#[cfg(test)]
mod tests;
