//! The run: which files, the checks over each, the baseline, the verdict.

use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

use crate::args::Args;
use crate::bare::BareBuild;
use crate::baseline::Baseline;
use crate::debt::Debt;
use crate::docs::DocCommentCheck;
use crate::fields::OpenFieldCheck;
use crate::inline_tests::InlineTestCheck;
use crate::manifest::ManifestCheck;
use crate::no_std::{CrateRoot, NoStdCheck};
use crate::report::Report;
use crate::syntax::SyntaxCheck;
use crate::test_code::TestCode;
use crate::workspace::Workspace;

/// One run over the workspace or the files named.
pub(crate) struct Gate {
    workspace: Workspace,
    baseline: Baseline,
    report: Report,
}

impl Gate {
    pub(crate) fn run(args: &Args) -> Result<()> {
        let workspace = Workspace::load()?;
        if args.bare() {
            return BareBuild::of(&workspace).run();
        }
        let baseline = if args.init() {
            Baseline::fresh()
        } else {
            Baseline::load(workspace.workspace_root())?
        };
        let mut gate = Gate {
            workspace,
            baseline,
            report: Report::default(),
        };
        gate.check(args.files())?;
        if args.init() {
            return gate.init();
        }
        if args.update() {
            return gate.update();
        }
        if !gate.report.print(&gate.baseline) {
            bail!("cargo losos-rules: code rules broken; see above");
        }
        Ok(())
    }

    /// Lowers the baseline to what the tree holds, moved code included.
    fn update(mut self) -> Result<()> {
        let recorded = self.baseline.baseline().clone();
        let dropped = self.baseline.lower(self.report.found());
        let held = Debt::held(self.workspace.workspace_root())?;
        Debt::follow(&mut self.baseline, &held, &recorded, self.report.found())?;
        self.baseline.save(&self.workspace)?;
        println!("cargo losos-rules: baseline lowered, {dropped} file(s) dropped");
        self.summary();
        Ok(())
    }

    /// Writes the first record of the rules that have none yet.
    fn init(mut self) -> Result<()> {
        let root = self.workspace.workspace_root();
        let started = Baseline::path(root).exists();
        if started && Debt::dir(root).exists() {
            bail!("the baselines exist; --init writes only the first ones");
        }
        if started {
            self.baseline = Baseline::load(root)?;
        }
        self.baseline.adopt(self.report.found(), started);
        self.baseline.save(&self.workspace)?;
        self.summary();
        Ok(())
    }

    /// The baseline's size, per rule.
    fn summary(&self) {
        println!("  {} files listed", self.baseline.baseline().len());
        for (rule, count) in self.baseline.totals() {
            println!("  {rule}: {count}");
        }
    }

    fn check(&mut self, named: &[PathBuf]) -> Result<()> {
        let all = self.workspace.rust_files(self.baseline.exclude())?;
        let test_code = TestCode::find(&self.workspace, &all);
        let (files, manifests) = if named.is_empty() {
            let manifests = self
                .workspace
                .packages()
                .iter()
                .map(|m| m.manifest_path().clone())
                .collect();
            (all, manifests)
        } else {
            self.pick(named)
        };
        for path in files {
            self.check_file(&path, test_code.contains(&path))?;
        }
        for manifest in manifests {
            let text = std::fs::read_to_string(&manifest)
                .with_context(|| format!("cannot read {}", manifest.display()))?;
            let file = self.workspace.relative(&manifest);
            self.report
                .add(&file, &ManifestCheck::check(&text), &self.baseline);
        }
        self.check_no_std()
    }

    /// Rule 8 over every member, whatever was named: it reads only the roots.
    fn check_no_std(&mut self) -> Result<()> {
        for member in self.workspace.packages() {
            let mut roots = Vec::new();
            for target in member.shipped() {
                let text = std::fs::read_to_string(target.src_path())
                    .with_context(|| format!("cannot read {}", target.src_path().display()))?;
                roots.push(CrateRoot::new(&text).is_no_std());
            }
            let file = self.workspace.relative(member.manifest_path());
            let findings = NoStdCheck::check(member, &roots);
            self.report.add(&file, &findings, &self.baseline);
        }
        Ok(())
    }

    /// Of the files named, the Rust files and manifests of members.
    fn pick(&self, named: &[PathBuf]) -> (Vec<PathBuf>, Vec<PathBuf>) {
        let mut files = Vec::new();
        let mut manifests = Vec::new();
        for path in named {
            let Ok(path) = std::fs::canonicalize(path) else {
                continue;
            };
            let Some(member) = self.workspace.member_of(&path) else {
                continue;
            };
            if path == *member.manifest_path() {
                manifests.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rs")
                && !self.workspace.is_excluded(&path, self.baseline.exclude())
                && !path.components().any(|part| part.as_os_str() == "target")
            {
                files.push(path);
            }
        }
        (files, manifests)
    }

    fn check_file(&mut self, path: &Path, in_tests: bool) -> Result<()> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        let file = self.workspace.relative(path);
        let mut findings = DocCommentCheck::check(&text);
        match syn::parse_file(&text) {
            Ok(file) => {
                findings.extend(SyntaxCheck::check(&file, in_tests));
                findings.extend(InlineTestCheck::check(&file, in_tests));
                findings.extend(OpenFieldCheck::check(&file, in_tests));
            }
            Err(error) => self
                .report
                .fail(format!("  {file}: does not parse: {error}")),
        }
        self.report.add(&file, &findings, &self.baseline);
        Ok(())
    }
}
