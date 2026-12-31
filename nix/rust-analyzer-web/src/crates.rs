//! The crates of a repository and of Rust's own library, as rust-analyzer
//! takes them.

use cfg::CfgOptions;
use ide::{CrateGraphBuilder, Edition, FileId};
use ide_db::base_db::{
    AbsPathBuf, CrateBuilderId, CrateDisplayName, CrateName, CrateOrigin, CrateWorkspaceData,
    DependencyBuilder, Env, LangCrateOrigin, TargetKind,
};
use intern::Symbol;
use losos_code_hints_core::{Crates, Target};
use std::collections::BTreeMap;
use triomphe::Arc;

pub(crate) struct Graph {
    graph: CrateGraphBuilder,
    folder: Arc<AbsPathBuf>,
    data: Arc<CrateWorkspaceData>,
}

impl Graph {
    pub(crate) fn of(
        texts: &BTreeMap<String, String>,
        numbers: &BTreeMap<String, FileId>,
    ) -> CrateGraphBuilder {
        let mut graph = Graph {
            graph: CrateGraphBuilder::default(),
            folder: Arc::new(AbsPathBuf::assert(paths::Utf8PathBuf::from("/"))),
            data: Arc::new(CrateWorkspaceData {
                target: Err("a browser has no rustc to ask".into()),
                toolchain: None,
            }),
        };
        let library = graph.library(numbers);
        let is_manifest = |path: &str| path == "Cargo.toml" || path.ends_with("/Cargo.toml");
        let manifests: Vec<_> = texts
            .iter()
            .filter(|(path, _)| is_manifest(path))
            .map(|(path, text)| (path.clone(), text.clone()))
            .collect();
        let files = texts.keys().cloned().collect();
        let targets = Crates::read(&manifests, &files).targets();
        let crates: Vec<Option<CrateBuilderId>> = targets
            .iter()
            .map(|target| Some(graph.own(target, *numbers.get(target.file())?)))
            .collect();
        for (target, number) in targets.iter().zip(&crates) {
            let Some(number) = *number else { continue };
            for (name, needed) in target.needs() {
                if let Some(needed) = crates[*needed] {
                    graph.link(number, name, needed, false);
                }
            }
            for (name, needed) in &library {
                graph.link(number, name, *needed, true);
            }
        }
        graph.graph
    }

    /// `core`, `alloc` and `std`, each with the ones before it.
    fn library(&mut self, numbers: &BTreeMap<String, FileId>) -> Vec<(&'static str, CrateBuilderId)> {
        let mut found: Vec<(&str, CrateBuilderId)> = Vec::new();
        let parts = [
            ("core", LangCrateOrigin::Core),
            ("alloc", LangCrateOrigin::Alloc),
            ("std", LangCrateOrigin::Std),
        ];
        for (name, origin) in parts {
            let Some(file) = numbers.get(&format!("/std/{name}/src/lib.rs")) else {
                continue;
            };
            let edition = Edition::Edition2024;
            let number = self.add(*file, edition, name, Self::linux(), CrateOrigin::Lang(origin));
            for (before, needed) in &found {
                self.link(number, before, *needed, true);
            }
            found.push((name, number));
        }
        found
    }

    fn own(&mut self, target: &Target, file: FileId) -> CrateBuilderId {
        let mut cfg = Self::linux();
        cfg.insert_atom(Symbol::intern("test"));
        for feature in target.features() {
            cfg.insert_key_value(Symbol::intern("feature"), Symbol::intern(feature));
        }
        let origin = CrateOrigin::Local {
            repo: None,
            name: Some(Symbol::intern(target.name())),
        };
        let edition = target.edition().parse().unwrap_or(Edition::CURRENT);
        self.add(file, edition, target.name(), cfg, origin)
    }

    fn add(
        &mut self,
        file: FileId,
        edition: Edition,
        name: &str,
        cfg: CfgOptions,
        origin: CrateOrigin,
    ) -> CrateBuilderId {
        self.graph.add_crate_root(
            file,
            edition,
            Some(CrateDisplayName::from_canonical_name(name)),
            None,
            cfg,
            None,
            Env::default(),
            origin,
            Vec::new(),
            TargetKind::Lib { is_proc_macro: false },
            self.folder.clone(),
            self.data.clone(),
        )
    }

    /// Lets one crate use another. Two packages that use each other's tests
    /// make a circle, which rust-analyzer refuses: the second is left out.
    fn link(&mut self, from: CrateBuilderId, name: &str, to: CrateBuilderId, library: bool) {
        let named = library && name == "alloc";
        let name = CrateName::normalize_dashes(name);
        let needed = DependencyBuilder::with_prelude(name, to, !named, library);
        let _circle = self.graph.add_dep(from, needed);
    }

    /// What `#[cfg]` answers on the machines LosOS runs on.
    fn linux() -> CfgOptions {
        let mut cfg = CfgOptions::default();
        for word in ["unix", "debug_assertions"] {
            cfg.insert_atom(Symbol::intern(word));
        }
        let pairs = [
            ("target_os", "linux"),
            ("target_family", "unix"),
            ("target_env", "gnu"),
            ("target_arch", "x86_64"),
            ("target_pointer_width", "64"),
            ("target_endian", "little"),
            ("target_has_atomic", "8"),
            ("target_has_atomic", "16"),
            ("target_has_atomic", "32"),
            ("target_has_atomic", "64"),
            ("target_has_atomic", "ptr"),
            ("panic", "unwind"),
        ];
        for (key, value) in pairs {
            cfg.insert_key_value(Symbol::intern(key), Symbol::intern(value));
        }
        cfg
    }
}
