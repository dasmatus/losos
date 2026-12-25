//! Which files are test code as a whole: a crate's `tests/` and
//! `benches/`, and the files of modules declared `#[cfg(test)] mod x;`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::attrs::Attributes;
use crate::workspace::Workspace;

/// The test files and folders of the workspace.
#[derive(Default)]
pub(crate) struct TestCode {
    files: BTreeSet<PathBuf>,
    dirs: Vec<PathBuf>,
}

impl TestCode {
    /// Reads every file that mentions `cfg(test)` for its test modules.
    pub(crate) fn find(workspace: &Workspace, files: &[PathBuf]) -> TestCode {
        let roots: BTreeSet<&Path> = workspace
            .packages()
            .iter()
            .flat_map(|member| {
                member
                    .targets()
                    .iter()
                    .map(|target| target.src_path().as_path())
            })
            .collect();
        let mut found = TestCode::default();
        for member in workspace.packages() {
            found.dirs.push(member.dir().join("tests"));
            found.dirs.push(member.dir().join("benches"));
        }
        for path in files {
            let Ok(text) = std::fs::read_to_string(path) else {
                continue;
            };
            if !text.contains("cfg(test)") {
                continue;
            }
            let Ok(file) = syn::parse_file(&text) else {
                continue;
            };
            let parent = path.parent().unwrap_or(Path::new("")).to_path_buf();
            let is_root = roots.contains(path.as_path())
                || matches!(
                    path.file_name().and_then(|n| n.to_str()),
                    Some("mod.rs" | "lib.rs" | "main.rs")
                );
            let dir = if is_root {
                parent.clone()
            } else {
                parent.join(path.file_stem().unwrap_or_default())
            };
            found.scan_items(&file.items, &dir, &parent);
        }
        found
    }

    /// Notes the test modules among `items`, whose module folder is `dir`;
    /// `file_dir` is where a `#[path]` is read from.
    fn scan_items(&mut self, items: &[syn::Item], dir: &Path, file_dir: &Path) {
        for item in items {
            let syn::Item::Mod(module) = item else {
                continue;
            };
            let name = module.ident.to_string();
            match &module.content {
                Some((_, inner)) => self.scan_items(inner, &dir.join(&name), file_dir),
                None if Attributes::new(&module.attrs).is_cfg_test() => {
                    if let Some(path) = Attributes::new(&module.attrs).path() {
                        self.files.insert(file_dir.join(path));
                    }
                    self.files.insert(dir.join(format!("{name}.rs")));
                    self.dirs.push(dir.join(&name));
                }
                None => {}
            }
        }
    }

    /// Whether `path` is test code from its first line.
    pub(crate) fn contains(&self, path: &Path) -> bool {
        self.files.contains(path) || self.dirs.iter().any(|dir| path.starts_with(dir))
    }
}
