//! One library or program of a package.

use alloc::{
    collections::BTreeSet,
    format,
    string::{String, ToString},
    vec::Vec,
};

use super::manifest::Manifest;

#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get, set(needs))]
pub struct Target {
    /// The package's folder, "" for the top.
    folder: String,
    /// Its first file, from the top.
    file: String,
    name: String,
    library: bool,
    edition: String,
    features: Vec<String>,
    /// The name its code uses for each crate, and that crate's number.
    needs: Vec<(String, usize)>,
}

impl Target {
    fn within(folder: &str, file: &str) -> String {
        if folder.is_empty() {
            file.to_string()
        } else {
            format!("{folder}/{file}")
        }
    }

    /// The targets of a package, where Cargo looks for them.
    pub(super) fn of(folder: &str, manifest: &Manifest, files: &BTreeSet<String>) -> Vec<Target> {
        let (path, name) = manifest.library();
        let path = path.as_deref().unwrap_or("src/lib.rs");
        let name = name.as_ref().unwrap_or(manifest.name());
        let mut found = Vec::from([(name.clone(), Self::within(folder, path), true)]);
        for (name, path) in manifest.programs() {
            found.push((name.clone(), Self::within(folder, path), false));
        }
        found.push((
            manifest.name().clone(),
            Self::within(folder, "src/main.rs"),
            false,
        ));
        for within in ["src/bin/", "tests/", "examples/", "benches/"] {
            found.extend(Self::each_in(&Self::within(folder, within), files));
        }
        let mut seen = BTreeSet::new();
        found.retain(|(_, file, _)| files.contains(file) && seen.insert(file.clone()));
        let targets = found.into_iter().map(|(name, file, library)| Target {
            folder: folder.to_string(),
            file,
            name: name.replace('-', "_"),
            library,
            edition: manifest.edition().clone(),
            features: manifest.features().clone(),
            needs: Vec::new(),
        });
        targets.collect()
    }

    /// Each file of a folder, and each folder in it with a `main.rs`.
    fn each_in(within: &str, files: &BTreeSet<String>) -> Vec<(String, String, bool)> {
        let below = files.range(within.to_string()..);
        below
            .take_while(|file| file.starts_with(within))
            .filter_map(|file| {
                let rest = file.strip_prefix(within)?;
                let name = rest.strip_suffix("/main.rs").or(rest.strip_suffix(".rs"))?;
                (!name.contains('/')).then(|| (name.to_string(), file.clone(), false))
            })
            .collect()
    }
}
