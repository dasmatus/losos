//! Nix, shell and C: format-check changed Nix files (flake evaluation
//! only when the flake itself changed, as it is the expensive one),
//! shellcheck changed scripts, and C/C++ through the Makefile's test
//! target only — there is no honest generic compile command without
//! the build system describing itself.

use alloc::vec::Vec;

use super::changed::Changed;
use super::jobs::JobList;
use super::{CheckJob, RepoSignals};

impl RepoSignals {
    pub(crate) fn plan_other(&self, changed: &Changed<'_>, jobs: &mut Vec<CheckJob>) {
        let nix = changed.with_ext(&["nix"]);
        if !nix.is_empty() {
            jobs.push(CheckJob::root_with_files(
                "nix-fmt",
                "nixfmt",
                &["--check"],
                &nix,
                "Nix files changed",
            ));
            if changed.named("flake.nix") {
                let args = ["flake", "check", "--no-build"];
                jobs.push_unique(CheckJob::at_root(
                    "nix-flake-check",
                    "nix",
                    &args,
                    "flake.nix changed",
                ));
            }
        }
        let mut sh = changed.with_ext(&["sh", "bash"]);
        if !sh.is_empty() {
            sh.dedup();
            jobs.push(CheckJob::root_with_files(
                "shell-shellcheck",
                "shellcheck",
                &[],
                &sh,
                "Shell scripts changed",
            ));
        }
        let c_like = changed.any_ext(&["c", "h", "cpp", "cc", "cxx", "hpp", "hh"]);
        if (c_like || changed.named("Makefile")) && self.make_targets.contains("test") {
            let reason = "C/C++ sources or Makefile changed";
            jobs.push_unique(CheckJob::at_root("make-test", "make", &["test"], reason));
        }
    }
}
