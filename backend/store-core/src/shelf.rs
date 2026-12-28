//! One catalogue source the store reads over the network: the MCP registry,
//! one Docker Hub search, or one repository of skills. A shelf only knows
//! how to read itself; [`crate::Kept`] decides when.

use alloc::{
    collections::BTreeMap,
    string::{String, ToString},
    vec::Vec,
};

use crate::{
    Frontmatter, Registry, RegistryFile, ServiceQuery, SkillSource, StoreItem, StoreKind, Taken,
    Text,
};

/// One bounded GET. A box runs `curl`; tests hand back recorded bodies.
pub trait Wire {
    /// # Errors
    /// When the address cannot be reached or answers too much.
    fn get(&mut self, url: &str, max_bytes: usize, timeout_secs: u32) -> Result<String, String>;
}

/// What a read of a skills repository needs from the box.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(new)]
pub struct SkillRules {
    /// The names that are not offered, the box's own skills among them.
    taken: Taken,
    /// Percent-encodes one path segment of an address.
    encode: fn(&str) -> String,
}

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
            .filter(|source| SkillSource::parse(source).is_ok())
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
    pub fn read(&self, wire: &mut dyn Wire, rules: &SkillRules) -> Result<Vec<StoreItem>, String> {
        match self {
            Self::Mcps => Self::read_mcps(wire),
            Self::Services(query) => Self::read_services(*query, wire),
            Self::Skills(source) => Self::read_skills(source, wire, rules),
        }
    }

    fn read_mcps(wire: &mut dyn Wire) -> Result<Vec<StoreItem>, String> {
        let registry = wire.get(RegistryFile::Entries.url(), 256 * 1024, 15)?;
        let words = wire
            .get(RegistryFile::Messages.url(), 2 * 1024 * 1024, 15)
            .map_or_else(|_| BTreeMap::new(), |body| Registry::descriptions(&body));
        Ok(Registry::items(&registry, &words))
    }

    fn read_services(query: ServiceQuery, wire: &mut dyn Wire) -> Result<Vec<StoreItem>, String> {
        let body = wire.get(&query.url(), 512 * 1024, 15)?;
        Ok(query.best(&body).into_iter().collect())
    }

    /// One request for the repository's tree, then the head of each skill's
    /// file. A skill whose file does not answer is left out.
    fn read_skills(
        source: &str,
        wire: &mut dyn Wire,
        rules: &SkillRules,
    ) -> Result<Vec<StoreItem>, String> {
        let source = SkillSource::parse(source).map_err(|error| error.to_string())?;
        // GitHub cuts a tree at 7 MB, so 8 MiB takes the largest it sends.
        let tree = wire.get(&source.tree_url(rules.encode), 8 * 1024 * 1024, 30)?;
        let mut items = Vec::new();
        for path in source.skill_paths(&tree, &rules.taken) {
            let front = wire
                .get(&source.raw_url(&path, rules.encode), 64 * 1024, 10)
                .ok()
                .and_then(|body| Frontmatter::read(&body));
            if let Some(front) = front.filter(|front| !rules.taken.holds(front.name())) {
                items.push(Self::skill(&source, &path, &front));
            }
        }
        Ok(items)
    }

    fn skill(source: &SkillSource, path: &str, front: &Frontmatter) -> StoreItem {
        let repository = source.repository();
        StoreItem::build()
            .id(StoreItem::id_for(
                "skill",
                &alloc::format!("{repository}:{path}"),
            ))
            .kind(StoreKind::Skill)
            .name(front.name().clone())
            .summary(front.description().clone())
            .source(source.label())
            .publisher(source.owner().clone())
            .verified(None)
            .category(
                path.split('/')
                    .next()
                    .and_then(|part| Text::clean(part, 60)),
            )
            .install_ref(SkillSource::install_ref(
                &repository,
                source.reference(),
                path,
            ))
            .icon_url(None)
            .done()
    }
}
