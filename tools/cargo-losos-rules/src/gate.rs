//! The run: which files, the checks over each, the baseline, the verdict.

use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

use crate::bare::BareBuild;
use crate::baseline::Baseline;
use crate::docs::DocCommentCheck;
use crate::manifest::ManifestCheck;
use crate::no_std::{CrateRoot, NoStdCheck};
use crate::report::Report;
use crate::syntax::SyntaxCheck;
use crate::test_code::TestCode;
use crate::workspace::Workspace;

/// What the command line asked for.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Args {
    pub(crate) update: bool,
    pub(crate) init: bool,
    pub(crate) bare: bool,
    pub(crate) files: Vec<PathBuf>,
}

impl Args {
    /// Reads the arguments after the program; cargo passes `losos-rules`
    /// first when it runs this as `cargo losos-rules`.
    pub(crate) fn parse(args: impl IntoIterator<Item = String>) -> Result<Args> {
        let mut parsed = Args::default();
        for (index, arg) in args.into_iter().enumerate() {
            match arg.as_str() {
                "losos-rules" if index == 0 => {}
                "--update" => parsed.update = true,
                "--init" => parsed.init = true,
                "--bare" => parsed.bare = true,
                flag if flag.starts_with("--") => bail!(
                    "unknown flag {flag}\nusage: cargo losos-rules [--update | --init | --bare] [FILE...]"
                ),
                file => parsed.files.push(PathBuf::from(file)),
            }
        }
        if (parsed.update || parsed.init || parsed.bare) && !parsed.files.is_empty() {
            bail!("--update, --init and --bare read the whole workspace; give them no files");
        }
        Ok(parsed)
    }
}

/// One run over the workspace or the files named.
pub(crate) struct Gate {
    workspace: Workspace,
    baseline: Baseline,
    report: Report,
}

impl Gate {
    pub(crate) fn run(args: &Args) -> Result<()> {
        let workspace = Workspace::load()?;
        if args.bare {
            return BareBuild::of(&workspace).run();
        }
        let baseline = if args.init {
            Baseline::fresh()
        } else {
            Baseline::load(&workspace.workspace_root)?
        };
        let mut gate = Gate {
            workspace,
            baseline,
            report: Report::default(),
        };
        gate.check(&args.files)?;
        if args.init {
            return gate.init();
        }
        if args.update {
            let dropped = gate.baseline.lower(&gate.report.found);
            gate.baseline.save(&gate.workspace.workspace_root)?;
            println!("cargo losos-rules: baseline lowered, {dropped} file(s) dropped");
            gate.summary();
            return Ok(());
        }
        if !gate.report.print(&gate.baseline) {
            bail!("cargo losos-rules: code rules broken; see above");
        }
        Ok(())
    }

    /// Writes the first baseline from what the tree holds now.
    fn init(mut self) -> Result<()> {
        let root = self.workspace.workspace_root.clone();
        if Baseline::path(&root).exists() {
            bail!(
                "{} exists; --init writes only the first one",
                Baseline::path(&root).display()
            );
        }
        self.baseline.baseline = std::mem::take(&mut self.report.found);
        self.baseline.save(&root)?;
        println!(
            "cargo losos-rules: wrote {}",
            Baseline::path(&root).display()
        );
        self.summary();
        Ok(())
    }

    /// The baseline's size, per rule.
    fn summary(&self) {
        println!("  {} files listed", self.baseline.baseline.len());
        for (rule, count) in self.baseline.totals() {
            println!("  {rule}: {count}");
        }
    }

    fn check(&mut self, named: &[PathBuf]) -> Result<()> {
        let all = self.workspace.rust_files(&self.baseline.exclude)?;
        let test_code = TestCode::find(&self.workspace, &all);
        let (files, manifests) = if named.is_empty() {
            let manifests = self
                .workspace
                .packages
                .iter()
                .map(|m| m.manifest_path.clone())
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
        for member in &self.workspace.packages {
            let mut roots = Vec::new();
            for target in member.shipped() {
                let text = std::fs::read_to_string(&target.src_path)
                    .with_context(|| format!("cannot read {}", target.src_path.display()))?;
                roots.push(CrateRoot(&text).is_no_std());
            }
            let file = self.workspace.relative(&member.manifest_path);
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
            if path == member.manifest_path {
                manifests.push(path);
            } else if path.extension().is_some_and(|ext| ext == "rs")
                && !self.workspace.is_excluded(&path, &self.baseline.exclude)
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
        match SyntaxCheck::check(&text, in_tests) {
            Ok(more) => findings.extend(more),
            Err(error) => self
                .report
                .fail(format!("  {file}: does not parse: {error}")),
        }
        self.report.add(&file, &findings, &self.baseline);
        Ok(())
    }
}
