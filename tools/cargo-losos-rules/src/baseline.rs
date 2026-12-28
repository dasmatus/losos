//! nix/cargo-rules.json: the findings of the ratcheted rules that were in
//! the tree when the rules came in, counted per file and rule. A count may
//! fall or stay but never rise, and an unlisted file must have none.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::debt::Debt;
use crate::rule::Rule;
use crate::workspace::Workspace;

/// Counts per rule name, for one file.
pub(crate) type Counts = BTreeMap<String, usize>;

/// The file as it is kept.
#[derive(Debug, Default, Deserialize, Serialize, losos_fields::Fields)]
#[fields(get, set(baseline), edit(baseline), new)]
pub(crate) struct Baseline {
    #[serde(default)]
    exclude: Vec<String>,
    #[serde(default)]
    baseline: BTreeMap<String, Counts>,
}

/// How a file's count of one rule compares with the baseline.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// Not listed, and it breaks the rule.
    New,
    /// Listed, and it breaks the rule more often than recorded.
    Grew { was: usize },
    /// Listed, and it breaks the rule less often: `--update` lowers it.
    Fell { was: usize },
    /// Unchanged, or not broken at all.
    Kept,
}

impl Baseline {
    pub(crate) fn path(root: &Path) -> PathBuf {
        root.join("nix").join("cargo-rules.json")
    }

    /// The first baseline: nothing recorded, generated code left out.
    pub(crate) fn fresh() -> Baseline {
        Baseline {
            exclude: vec!["backend/src/plugin/bindings.rs".to_owned()],
            baseline: BTreeMap::new(),
        }
    }

    pub(crate) fn load(root: &Path) -> Result<Baseline> {
        let path = Self::path(root);
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        let mut baseline: Baseline = serde_json::from_str(&text)
            .with_context(|| format!("{} is not valid", path.display()))?;
        for (file, counts) in Debt::load(root)? {
            baseline.baseline.entry(file).or_default().extend(counts);
        }
        Ok(baseline)
    }

    /// Writes both records: this file, and the debt of each crate.
    pub(crate) fn save(&self, workspace: &Workspace) -> Result<()> {
        let mut own = Baseline {
            exclude: self.exclude.clone(),
            baseline: BTreeMap::new(),
        };
        let mut debt = Debt::default();
        for (file, counts) in &self.baseline {
            for (rule, count) in counts {
                let into = if Rule::names_debt(rule) {
                    debt.counts_of(workspace, file)
                } else {
                    own.baseline.entry(file.clone()).or_default()
                };
                into.insert(rule.clone(), *count);
            }
        }
        debt.save(workspace.workspace_root())?;
        let path = Self::path(workspace.workspace_root());
        let text = serde_json::to_string_pretty(&own)? + "\n";
        std::fs::write(&path, text).with_context(|| format!("cannot write {}", path.display()))
    }

    /// Takes in what a first run found: only the debt when the rest has
    /// `started`, everything when it has not.
    pub(crate) fn adopt(&mut self, found: &BTreeMap<String, Counts>, started: bool) {
        for (file, counts) in found {
            for (rule, count) in counts {
                if !started || Rule::names_debt(rule) {
                    let recorded = self.baseline.entry(file.clone()).or_default();
                    recorded.insert(rule.clone(), *count);
                }
            }
        }
    }

    /// Compares `now` findings of `rule` in `file` with the record.
    pub(crate) fn verdict(&self, file: &str, rule: Rule, now: usize) -> Verdict {
        let Some(recorded) = self.baseline.get(file) else {
            return if now > 0 { Verdict::New } else { Verdict::Kept };
        };
        let was = recorded.get(rule.name()).copied().unwrap_or(0);
        match now.cmp(&was) {
            std::cmp::Ordering::Greater => Verdict::Grew { was },
            std::cmp::Ordering::Less => Verdict::Fell { was },
            std::cmp::Ordering::Equal => Verdict::Kept,
        }
    }

    /// Lowers every count to what `found` holds; a file missing from
    /// `found` counts nothing. Never raises a count or adds a file.
    pub(crate) fn lower(&mut self, found: &BTreeMap<String, Counts>) -> usize {
        let before = self.baseline.len();
        let empty = Counts::new();
        for (file, recorded) in &mut self.baseline {
            let now = found.get(file).unwrap_or(&empty);
            for (rule, count) in recorded.iter_mut() {
                *count = (*count).min(now.get(rule).copied().unwrap_or(0));
            }
            recorded.retain(|_, count| *count > 0);
        }
        self.baseline.retain(|_, recorded| !recorded.is_empty());
        before - self.baseline.len()
    }

    /// Total findings recorded per rule.
    pub(crate) fn totals(&self) -> Counts {
        let mut totals = Counts::new();
        for recorded in self.baseline.values() {
            for (rule, count) in recorded {
                *totals.entry(rule.clone()).or_default() += count;
            }
        }
        totals
    }
}
