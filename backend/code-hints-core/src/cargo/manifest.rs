//! What one `Cargo.toml` says that a language server needs to know.

use alloc::{
    collections::BTreeMap,
    string::{String, ToString},
    vec::Vec,
};
use toml::{Table, Value};

/// One `Cargo.toml`. A workspace's own, with no package, has no name.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get)]
pub(super) struct Manifest {
    name: String,
    edition: String,
    /// The edition its members may take over, when it is a workspace.
    shared: Option<String>,
    /// The library's file and name, where they are given.
    library: (Option<String>, Option<String>),
    /// Programs with a file of their own choosing: name and file.
    programs: Vec<(String, String)>,
    /// The name code uses for each dependency, and the package it is.
    needs: BTreeMap<String, String>,
    features: Vec<String>,
}

impl Manifest {
    pub(super) fn read(text: &str) -> Option<Manifest> {
        let whole: Table = text.parse().ok()?;
        let package = Self::table(&whole, "package");
        let workspace = Self::table(&whole, "workspace");
        let shared = workspace.and_then(|workspace| Self::table(workspace, "package"));
        let library = Self::table(&whole, "lib");
        Some(Manifest {
            name: Self::text(package, "name").unwrap_or_default(),
            // A package that names none is of the first edition.
            edition: match package.and_then(|package| package.get("edition")) {
                Some(Value::String(edition)) => edition.clone(),
                Some(_) => String::new(),
                None => "2015".to_string(),
            },
            shared: Self::text(shared, "edition"),
            library: (Self::text(library, "path"), Self::text(library, "name")),
            programs: Self::programs_of(&whole),
            needs: Self::needs_of(&whole),
            features: Self::table(&whole, "features")
                .map(|features| features.keys().cloned().collect())
                .unwrap_or_default(),
        })
    }

    fn table<'a>(within: &'a Table, name: &str) -> Option<&'a Table> {
        within.get(name)?.as_table()
    }

    fn text(within: Option<&Table>, name: &str) -> Option<String> {
        Some(within?.get(name)?.as_str()?.to_string())
    }

    fn programs_of(whole: &Table) -> Vec<(String, String)> {
        let programs = whole.get("bin").and_then(Value::as_array);
        programs
            .into_iter()
            .flatten()
            .filter_map(|program| {
                let program = program.as_table();
                Some((Self::text(program, "name")?, Self::text(program, "path")?))
            })
            .collect()
    }

    fn needs_of(whole: &Table) -> BTreeMap<String, String> {
        ["dependencies", "dev-dependencies"]
            .into_iter()
            .filter_map(|kind| Self::table(whole, kind))
            .flatten()
            .map(|(alias, need)| {
                let package = Self::text(need.as_table(), "package");
                (alias.clone(), package.unwrap_or_else(|| alias.clone()))
            })
            .collect()
    }

    /// Takes the workspace's edition where the package names none itself.
    pub(super) fn inherit(&mut self, edition: Option<&String>) {
        if self.edition.is_empty() {
            self.edition = edition.cloned().unwrap_or_else(|| "2021".to_string());
        }
    }
}
