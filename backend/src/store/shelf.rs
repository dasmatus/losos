//! One catalogue source the store reads over the network: the MCP registry,
//! one Docker Hub search, or one repository of skills. A shelf only knows
//! how to read itself; [`super::shelves`] decides when.

use std::collections::BTreeMap;

use super::{
    clean, id_for, implemented_skill_names, is_excluded, parse_descriptions, parse_frontmatter,
    parse_openchamber, parse_source_spec, raw_skill_url, skill_install_ref, skill_paths, tree_url,
    ServiceQuery, StoreItem, StoreKind, Wire, OPENCHAMBER_I18N_URL, OPENCHAMBER_REGISTRY_URL,
};

/// One source of catalogue rows, read and kept on its own so that a source
/// that fails or is slow holds up no other.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Shelf {
    /// `OpenChamber`'s registry of integrations.
    Mcps,
    /// One Docker Hub search.
    Services(ServiceQuery),
    /// One repository of skills, `owner/repo[/subpath][#ref]`.
    Skills(String),
}

impl Shelf {
    /// The repositories every box lists skills from. The last is the curated
    /// part of openai/skills, as opposed to the plugins in openai/plugins.
    #[must_use]
    pub fn default_skills() -> Vec<Self> {
        [
            "backnotprop/pstack",
            "mattpocock/skills",
            "anthropics/skills",
            "openai/plugins",
            "dasmatus/dots",
            "openai/skills/skills/.curated",
        ]
        .into_iter()
        .map(|source| Self::Skills(source.into()))
        .collect()
    }

    /// The repositories a person added, from a comma or space separated
    /// list. An entry of any other shape is dropped, never fetched.
    #[must_use]
    pub fn added_skills(raw: &str) -> Vec<Self> {
        raw.split([',', ' ', '\n'])
            .filter(|source| parse_source_spec(source).is_ok())
            .take(8)
            .map(|source| Self::Skills(source.into()))
            .collect()
    }

    /// The name the page gives a source that could not be read.
    #[must_use]
    pub fn source(&self) -> &str {
        match self {
            Self::Mcps => "OpenChamber",
            Self::Services(_) => "Docker Hub",
            Self::Skills(source) => source,
        }
    }

    /// Read the source now, blocking.
    /// # Errors
    /// When the source does not answer, or answers more than its limit.
    pub fn read(&self, wire: &mut dyn Wire) -> Result<Vec<StoreItem>, String> {
        match self {
            Self::Mcps => Self::read_mcps(wire),
            Self::Services(query) => Self::read_services(*query, wire),
            Self::Skills(source) => Self::read_skills(source, wire),
        }
    }

    fn read_mcps(wire: &mut dyn Wire) -> Result<Vec<StoreItem>, String> {
        let registry = wire.get(OPENCHAMBER_REGISTRY_URL, 256 * 1024, 15)?;
        let words = wire
            .get(OPENCHAMBER_I18N_URL, 2 * 1024 * 1024, 15)
            .map_or_else(|_| BTreeMap::new(), |body| parse_descriptions(&body));
        Ok(parse_openchamber(&registry, &words))
    }

    fn read_services(query: ServiceQuery, wire: &mut dyn Wire) -> Result<Vec<StoreItem>, String> {
        let body = wire.get(&query.url(), 512 * 1024, 15)?;
        Ok(query.best(&body).into_iter().collect())
    }

    /// One request for the repository's tree, then the head of each skill's
    /// file. A skill whose file does not answer is left out.
    fn read_skills(source: &str, wire: &mut dyn Wire) -> Result<Vec<StoreItem>, String> {
        let spec = parse_source_spec(source).map_err(|e| e.to_string())?;
        let (owner, repo, subpath, reference) = &spec;
        // GitHub cuts a tree at 7 MB, so 8 MiB takes the largest it sends:
        // openai/plugins passed the 2 MiB that was the limit here before.
        let tree = wire.get(&tree_url(owner, repo, reference), 8 * 1024 * 1024, 30)?;
        let excluded = implemented_skill_names();
        let mut items = Vec::new();
        for path in skill_paths(&spec, &tree) {
            let front = wire
                .get(&raw_skill_url(owner, repo, reference, &path), 64 * 1024, 10)
                .ok()
                .and_then(|body| parse_frontmatter(&body));
            let Some((name, summary)) = front else {
                continue;
            };
            if is_excluded(&name, &excluded) {
                continue;
            }
            items.push(StoreItem {
                id: id_for("skill", &format!("{owner}/{repo}:{path}")),
                kind: StoreKind::Skill,
                name,
                summary,
                source: if subpath.is_empty() {
                    format!("{owner}/{repo}")
                } else {
                    format!("{owner}/{repo}/{subpath}")
                },
                publisher: owner.clone(),
                verified: None,
                category: path.split('/').next().and_then(|part| clean(part, 60)),
                install_ref: skill_install_ref(&format!("{owner}/{repo}"), reference, &path),
                icon_url: None,
            });
        }
        Ok(items)
    }
}
