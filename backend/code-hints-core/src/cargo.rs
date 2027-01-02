//! The crates of a repository, read from its `Cargo.toml` files. Cargo does
//! not run in a browser, and crates from crates.io are left out.

use alloc::{
    collections::{BTreeMap, BTreeSet},
    format,
    string::{String, ToString},
    vec::Vec,
};

use manifest::Manifest;
pub use target::Target;

mod manifest;
mod target;

/// Every package of a repository.
pub struct Crates {
    /// The folder of each `Cargo.toml` with a package in it.
    packages: BTreeMap<String, Manifest>,
    targets: Vec<Target>,
}

impl Crates {
    /// Reads the `Cargo.toml` files (path and text); `files` is every path
    /// there is, which says what targets a package has.
    #[must_use]
    pub fn read(manifests: &[(String, String)], files: &BTreeSet<String>) -> Crates {
        let mut found = BTreeMap::new();
        for (path, text) in manifests {
            let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
            if let Some(manifest) = Manifest::read(text) {
                found.insert(folder.to_string(), manifest);
            }
        }
        let editions: BTreeMap<String, String> = found
            .iter()
            .filter_map(|(folder, manifest)| Some((folder.clone(), manifest.shared().clone()?)))
            .collect();
        found.retain(|_, manifest| !manifest.name().is_empty());
        for (folder, manifest) in &mut found {
            manifest.inherit(Self::above(&editions, folder));
        }
        let targets = found
            .iter()
            .flat_map(|(folder, manifest)| Target::of(folder, manifest, files))
            .collect();
        Crates {
            packages: found,
            targets,
        }
    }

    /// The edition of the workspace a folder is in: the nearest above it.
    fn above<'a>(editions: &'a BTreeMap<String, String>, folder: &str) -> Option<&'a String> {
        let holds = |outer: &&String| {
            outer.is_empty() || folder == *outer || folder.starts_with(&format!("{outer}/"))
        };
        let nearest = editions
            .keys()
            .filter(holds)
            .max_by_key(|outer| outer.len())?;
        editions.get(nearest)
    }

    /// The number of each package's library, by the package's name.
    fn libraries(&self) -> BTreeMap<&String, usize> {
        let numbered = self.targets.iter().enumerate();
        numbered
            .filter(|(_, target)| target.library())
            .filter_map(|(number, target)| {
                Some((self.packages.get(target.folder())?.name(), number))
            })
            .collect()
    }

    /// Its libraries and programs, each with the ones it uses by their
    /// number in this list.
    #[must_use]
    pub fn targets(self) -> Vec<Target> {
        let needs: Vec<Vec<(String, usize)>> = {
            let libraries = self.libraries();
            let targets = self.targets.iter().enumerate();
            targets
                .map(|(number, target)| self.needs(number, target, &libraries))
                .collect()
        };
        let mut targets = self.targets;
        for (target, needs) in targets.iter_mut().zip(needs) {
            target.set_needs(needs);
        }
        targets
    }

    /// The names a target's code uses, and the number of each one's library.
    fn needs(
        &self,
        number: usize,
        target: &Target,
        libraries: &BTreeMap<&String, usize>,
    ) -> Vec<(String, usize)> {
        let Some(package) = self.packages.get(target.folder()) else {
            return Vec::new();
        };
        let own = package.library().1.as_ref().unwrap_or(package.name());
        let named = package.needs().iter().chain([(own, package.name())]);
        named
            .filter_map(|(alias, name)| Some((alias, *libraries.get(name)?)))
            .filter(|(_, library)| *library != number)
            .map(|(alias, library)| (alias.replace('-', "_"), library))
            .collect()
    }
}

#[cfg(test)]
mod tests;
