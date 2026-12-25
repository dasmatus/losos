//! What one run found, sorted into what fails it and what only informs.

use std::collections::BTreeMap;

use crate::baseline::{Baseline, Counts, Verdict};
use crate::rule::{Finding, Rule};

/// The findings of one run, file by file.
#[derive(Default, losos_fields::Fields)]
#[fields(get(found), edit(found))]
pub(crate) struct Report {
    /// Counts of the ratcheted rules, per file, for `--update`.
    found: BTreeMap<String, Counts>,
    broken: Vec<String>,
    fell: Vec<String>,
    checked: usize,
}

impl Report {
    fn list(file: &str, findings: &[&Finding], into: &mut Vec<String>) {
        for finding in findings {
            into.push(format!(
                "  {file}: {} ({})",
                finding.what(),
                finding.rule().name()
            ));
        }
    }

    /// Weighs one file's findings against the baseline.
    pub(crate) fn add(&mut self, file: &str, findings: &[Finding], baseline: &Baseline) {
        self.checked += 1;
        for rule in Rule::all() {
            let of_rule: Vec<&Finding> = findings.iter().filter(|f| f.rule() == rule).collect();
            if !rule.is_baselined() {
                Self::list(file, &of_rule, &mut self.broken);
                continue;
            }
            if !of_rule.is_empty() {
                self.found
                    .entry(file.to_owned())
                    .or_default()
                    .insert(rule.name().to_owned(), of_rule.len());
            }
            match baseline.verdict(file, rule, of_rule.len()) {
                Verdict::New => Self::list(file, &of_rule, &mut self.broken),
                Verdict::Grew { was } => {
                    self.broken.push(format!(
                        "  {file}: {} × {}, was {was}:",
                        of_rule.len(),
                        rule.name()
                    ));
                    Self::list(file, &of_rule, &mut self.broken);
                }
                Verdict::Fell { was } => self.fell.push(format!(
                    "  {file}: {} × {}, recorded {was}",
                    of_rule.len(),
                    rule.name()
                )),
                Verdict::Kept => {}
            }
        }
    }

    /// A problem that is not a rule, such as a file that does not parse.
    pub(crate) fn fail(&mut self, line: String) {
        self.broken.push(line);
    }

    /// Prints the report; true when nothing fails it.
    pub(crate) fn print(&self, baseline: &Baseline) -> bool {
        if !self.fell.is_empty() {
            println!("cargo losos-rules: these counts fell; run `cargo losos-rules --update`:");
            println!("{}", self.fell.join("\n"));
        }
        if !self.broken.is_empty() {
            eprintln!("cargo losos-rules: code rules broken (.claude/CLAUDE.md, Rules):");
            eprintln!("{}", self.broken.join("\n"));
            eprintln!("The rules:");
            for rule in Rule::all() {
                eprintln!("  {}: {}", rule.name(), rule.explain());
            }
            eprintln!(
                "Old code that moved to another file keeps its inline-test and open-field \
                 findings: run `cargo losos-rules --update`."
            );
            return false;
        }
        println!(
            "cargo losos-rules: {} files checked, {} baselined and not getting worse",
            self.checked,
            baseline.baseline().len()
        );
        true
    }
}
