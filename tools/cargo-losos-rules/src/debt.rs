//! nix/rule-debt/cargo/<crate>.json: the old findings of the rules kept per
//! crate, so two changes to different crates never edit the same file. An
//! entry may follow code to a new file; the workspace's total may only fall.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

use crate::baseline::{Baseline, Counts};
use crate::rule::Rule;
use crate::workspace::Workspace;

/// Counts per file, per crate.
#[derive(Default)]
pub(crate) struct Debt {
    crates: BTreeMap<String, BTreeMap<String, Counts>>,
}

impl Debt {
    pub(crate) fn dir(root: &Path) -> PathBuf {
        root.join("nix").join("rule-debt").join("cargo")
    }

    fn files(root: &Path) -> Result<Vec<PathBuf>> {
        let dir = Self::dir(root);
        if !dir.exists() {
            return Ok(Vec::new());
        }
        let mut files = Vec::new();
        for entry in
            std::fs::read_dir(&dir).with_context(|| format!("cannot list {}", dir.display()))?
        {
            files.push(entry?.path());
        }
        files.retain(|path| path.extension().is_some_and(|ext| ext == "json"));
        Ok(files)
    }

    /// The rules whose total is held already: the `cargo` list of
    /// nix/rule-debt/rules.json, which nix/check-baselines.ts reads too.
    pub(crate) fn held(root: &Path) -> Result<Vec<String>> {
        let path = root.join("nix").join("rule-debt").join("rules.json");
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        let mut lists: BTreeMap<String, Vec<String>> = serde_json::from_str(&text)
            .with_context(|| format!("{} is not valid", path.display()))?;
        Ok(lists.remove("cargo").unwrap_or_default())
    }

    /// Every crate's record, as one map from file to counts.
    pub(crate) fn load(root: &Path) -> Result<BTreeMap<String, Counts>> {
        let mut all = BTreeMap::new();
        for path in Self::files(root)? {
            let text = std::fs::read_to_string(&path)
                .with_context(|| format!("cannot read {}", path.display()))?;
            let one: BTreeMap<String, Counts> = serde_json::from_str(&text)
                .with_context(|| format!("{} is not valid", path.display()))?;
            all.extend(one);
        }
        Ok(all)
    }

    /// The counts of `file`, in the record of the crate that holds it.
    pub(crate) fn counts_of(&mut self, workspace: &Workspace, file: &str) -> &mut Counts {
        let path = workspace.workspace_root().join(file);
        let name = workspace
            .member_of(&path)
            .map_or("other", |member| member.name().as_str());
        self.crates
            .entry(name.to_owned())
            .or_default()
            .entry(file.to_owned())
            .or_default()
    }

    /// Writes one file per crate and removes those of crates without debt.
    pub(crate) fn save(&self, root: &Path) -> Result<()> {
        let dir = Self::dir(root);
        std::fs::create_dir_all(&dir).with_context(|| format!("cannot make {}", dir.display()))?;
        for path in Self::files(root)? {
            let name = path.file_stem().unwrap_or_default().to_string_lossy();
            if !self.crates.contains_key(name.as_ref()) {
                std::fs::remove_file(&path)
                    .with_context(|| format!("cannot remove {}", path.display()))?;
            }
        }
        for (name, files) in &self.crates {
            let path = dir.join(format!("{name}.json"));
            let text = serde_json::to_string_pretty(files)? + "\n";
            std::fs::write(&path, text)
                .with_context(|| format!("cannot write {}", path.display()))?;
        }
        Ok(())
    }

    fn total(rule: Rule, files: &BTreeMap<String, Counts>) -> usize {
        files
            .values()
            .filter_map(|counts| counts.get(rule.name()))
            .sum()
    }

    /// Records each debt rule as `found`, wherever the code now is. Refused
    /// when `found` holds more of a `held` rule than `recorded`, the record
    /// as it was read, because then some of it is new.
    pub(crate) fn follow(
        baseline: &mut Baseline,
        held: &[String],
        recorded: &BTreeMap<String, Counts>,
        found: &BTreeMap<String, Counts>,
    ) -> Result<()> {
        for rule in Rule::all().into_iter().filter(|rule| rule.is_debt()) {
            let was = Self::total(rule, recorded);
            let now = Self::total(rule, found);
            if now > was && held.iter().any(|name| name == rule.name()) {
                bail!(
                    "{now} × {} in the workspace, {was} recorded: {} of them are new; fix those first",
                    rule.name(),
                    now - was
                );
            }
        }
        baseline.adopt(found, true);
        Ok(())
    }
}
