//! `uses: losos/nix-build`: build one flake output with Nix in the job's
//! container and keep what it made as an artifact of the run, the way a
//! build service hands back its result. A `dockerTools` image is one file
//! (`result` is the tarball), so an image comes back ready for
//! `podman load`.

use super::{Engine, StepResult};
use crate::ci::expr;
use crate::ci::runner::artifacts::Missing;
use crate::ci::runner::sandbox::Exit;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::time::Duration;

/// What a `with:` of the step may name.
struct Build {
    installable: String,
    name: String,
}

impl Build {
    /// The step's `with`: `flake` (default `.#default`) and `name`
    /// (default `nix-build`). Either one is refused when the shell could
    /// read it as more than one word or as an option.
    fn from(with: &Map<String, Value>) -> Result<Build, String> {
        let get = |k: &str| with.get(k).map(expr::to_text).unwrap_or_default();
        let installable = match get("flake").trim() {
            "" => ".#default".to_string(),
            f => f.to_string(),
        };
        let fits = installable
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._#/:+-?=&~@".contains(&b));
        if !fits || installable.starts_with('-') {
            return Err(format!(
                "{installable} is not a flake output Mesh CI builds"
            ));
        }
        let name = match get("name").trim() {
            "" => "nix-build".to_string(),
            n => n.to_string(),
        };
        if !crate::ci::artifacts::Artifact::valid_name(&name) {
            return Err(format!("{name} is not an artifact name"));
        }
        Ok(Build { installable, name })
    }

    /// The folder in the workspace the result is copied into.
    fn folder(&self) -> String {
        format!(".losos-nix/{}", self.name)
    }

    /// The script the container runs: build, then copy the result out of
    /// the store, following its links, so the artifact holds files. A
    /// result that is one file keeps its name without the store hash.
    fn script(&self) -> String {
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

impl Engine<'_, '_> {
    pub(super) fn nix_build(
        &mut self,
        with: &Map<String, Value>,
        env: &BTreeMap<String, String>,
        cwd: &str,
        timeout: Duration,
    ) -> StepResult {
        let failure = |outputs| StepResult {
            outcome: "failure",
            outputs,
        };
        let build = match Build::from(with) {
            Ok(b) => b,
            Err(e) => {
                self.log(&format!("##[error]{e}"));
                return failure(Map::new());
            }
        };
        self.log(&format!("Building {} with Nix.", build.installable));
        self.counter += 1;
        let (host, inside) = self.file(&format!("_nix_{}.sh", self.counter));
        if let Err(e) = std::fs::write(&host, build.script()) {
            self.log(&format!("##[error]{e}"));
            return failure(Map::new());
        }
        let argv = vec!["bash".into(), "--noprofile".into(), "--norc".into(), inside];
        let (mut outputs, mut state) = (Map::new(), Map::new());
        let exit = self.exec(&argv, env, cwd, timeout, None, (&mut outputs, &mut state));
        match exit {
            Ok(Exit::Code(0)) => {}
            Ok(other) => return self.finish(other, Map::new()),
            Err(e) => {
                self.log(&format!("##[error]{e}"));
                return failure(Map::new());
            }
        }
        let kept = self
            .transfer()
            .pack(&build.folder(), Missing::Error)
            .and_then(|data| {
                let data = data.unwrap_or_default();
                (self.job.keep)(&build.name, &data).map(|()| data.len())
            });
        match kept {
            Ok(size) => {
                self.log(&format!(
                    "Kept {} ({size} bytes gzipped) with the run.",
                    build.name
                ));
                let at = format!("{}/{}", self.job.sandbox.inside().workspace, build.folder());
                let mut outputs = Map::new();
                outputs.insert("artifact-name".into(), json!(build.name));
                outputs.insert("path".into(), json!(at));
                StepResult {
                    outcome: "success",
                    outputs,
                }
            }
            Err(e) => {
                self.log(&format!("##[error]{e:#}"));
                failure(Map::new())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Build;
    use serde_json::{json, Map, Value};

    fn with(pairs: &[(&str, &str)]) -> Map<String, Value> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), json!(v)))
            .collect()
    }

    #[test]
    fn a_build_names_one_output_and_one_artifact() {
        let b = Build::from(&with(&[])).unwrap();
        assert_eq!(
            (b.installable.as_str(), b.name.as_str()),
            (".#default", "nix-build")
        );
        let b = Build::from(&with(&[
            ("flake", ".#packages.x86_64-linux.site"),
            ("name", "site"),
        ]))
        .unwrap();
        assert!(b.script().contains("-- '.#packages.x86_64-linux.site'"));
        assert_eq!(b.folder(), ".losos-nix/site");
        for bad in ["--impure", ".#a; rm -rf /", ".#a b", "'x'", "$(id)"] {
            assert!(Build::from(&with(&[("flake", bad)])).is_err(), "{bad}");
        }
        assert!(Build::from(&with(&[("name", "../up")])).is_err());
    }
}
