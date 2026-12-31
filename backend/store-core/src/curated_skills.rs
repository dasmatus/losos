//! The checked-in skills the store offers when no repository answers.

use alloc::vec::Vec;

use crate::{SkillSource, StoreItem, StoreKind, Taken};

/// One checked-in skill.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum CuratedSkill {
    Architect,
    Brainstorming,
    AlgorithmicArt,
    AspnetCore,
    BrainstormingAddon,
}

impl CuratedSkill {
    fn every() -> [Self; 5] {
        [
            Self::Architect,
            Self::Brainstorming,
            Self::AlgorithmicArt,
            Self::AspnetCore,
            Self::BrainstormingAddon,
        ]
    }

    fn name(self) -> &'static str {
        match self {
            Self::Architect => "architect",
            Self::Brainstorming => "brainstorming",
            Self::AlgorithmicArt => "algorithmic-art",
            Self::AspnetCore => "aspnet-core",
            Self::BrainstormingAddon => "brainstorming-addon",
        }
    }

    fn summary(self) -> &'static str {
        match self {
            Self::Architect => "Sketch types, signatures and module structure before code.",
            Self::Brainstorming => "Explore the design space before committing to a shape.",
            Self::AlgorithmicArt => "Create generative art with seeded randomness.",
            Self::AspnetCore => "Build and review ASP.NET Core applications.",
            Self::BrainstormingAddon => "Stress-test a plan before showing it.",
        }
    }

    fn publisher(self) -> &'static str {
        match self {
            Self::Architect => "backnotprop",
            Self::Brainstorming => "mattpocock",
            Self::AlgorithmicArt => "anthropics",
            Self::AspnetCore => "openai",
            Self::BrainstormingAddon => "dasmatus",
        }
    }

    /// The repository it is in, `owner/repo`.
    fn source(self) -> &'static str {
        match self {
            Self::Architect => "backnotprop/pstack",
            Self::Brainstorming => "mattpocock/skills",
            Self::AlgorithmicArt => "anthropics/skills",
            Self::AspnetCore => "openai/skills",
            Self::BrainstormingAddon => "dasmatus/dots",
        }
    }

    /// Its file in that repository.
    fn path(self) -> &'static str {
        match self {
            Self::Architect => "skills/architect/SKILL.md",
            Self::Brainstorming => "skills/brainstorming/SKILL.md",
            Self::AlgorithmicArt => "skills/algorithmic-art/SKILL.md",
            Self::AspnetCore => "skills/.curated/aspnet-core/SKILL.md",
            Self::BrainstormingAddon => "skills/brainstorming-addon/SKILL.md",
        }
    }

    fn item(self) -> StoreItem {
        StoreItem::build()
            .id(StoreItem::id_for("skill:curated", self.name()))
            .kind(StoreKind::Skill)
            .name(self.name().into())
            .summary(self.summary().into())
            .source(self.source().into())
            .publisher(self.publisher().into())
            .author(None)
            .author_url(None)
            .verified(None)
            .category(Some("skills".into()))
            .install_ref(SkillSource::install_ref(self.source(), "main", self.path()))
            .icon_url(None)
            .done()
    }

    /// Every checked-in skill as a store entry, but for one whose name the
    /// box has `taken` itself.
    #[must_use]
    pub fn items(taken: &Taken) -> Vec<StoreItem> {
        Self::every()
            .into_iter()
            .filter(|skill| !taken.holds(skill.name()))
            .map(Self::item)
            .collect()
    }
}
