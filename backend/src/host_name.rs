//! The box's name on the LAN and on its edge, `losos.hostName`.
//!
//! A new box is called `<adjective>-losos`, the adjective drawn from
//! `host_name/adjectives.txt`: the installer writes it into the clone's
//! `modules/overrides.nix`, so the first boot already answers as
//! `<name>.local`. A name an admin sets is kept as typed. A picked name is
//! drawn again only when another box holds it ([`clash`]).

use rand::seq::IndexedRandom;
use rand::Rng;

pub mod clash;
pub mod look;

/// A value for `losos.hostName`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostName(pub String);

/// The adjectives a picked name starts with, in the data file's order.
struct Adjectives(Vec<&'static str>);

impl Adjectives {
    /// Every word of the data file: comments and blank lines are skipped.
    fn listed() -> Self {
        Self(
            include_str!("host_name/adjectives.txt")
                .lines()
                .map(str::trim)
                .filter(|w| !w.is_empty() && !w.starts_with('#'))
                .collect(),
        )
    }

    fn holds(&self, word: &str) -> bool {
        self.0.contains(&word)
    }
}

impl HostName {
    /// The name every box ships with in the tree (`modules/overrides.nix`).
    pub(crate) fn stock() -> Self {
        Self("losos".to_string())
    }

    /// A fresh `<adjective>-losos`.
    pub fn pick(rng: &mut impl Rng) -> Self {
        Self::stock().pick_besides(rng)
    }

    /// A picked name other than this one, so a box that has to give its name
    /// up never draws it again.
    pub(crate) fn pick_besides(&self, rng: &mut impl Rng) -> Self {
        let words = Adjectives::listed();
        let others: Vec<&str> = words
            .0
            .iter()
            .copied()
            .filter(|w| self.0 != Self::from_word(w).0)
            .collect();
        let word = others.choose(rng).copied().unwrap_or("calm");
        Self::from_word(word)
    }

    fn from_word(word: &str) -> Self {
        Self(format!("{word}-{}", Self::stock().0))
    }

    /// Whether this is a name the box drew itself: `<listed adjective>-losos`.
    /// Only such a name is ever drawn again; the stock name and any other
    /// name are left alone.
    pub(crate) fn is_picked(&self) -> bool {
        let suffix = format!("-{}", Self::stock().0);
        self.0
            .strip_suffix(&suffix)
            .is_some_and(|word| Adjectives::listed().holds(word))
    }

    /// The name `overrides.nix` assigns, or the stock one when it assigns none.
    pub(crate) fn read_from(overrides: &str) -> Self {
        Self(crate::overrides::Overrides(overrides).settings().host_name)
    }

    /// `overrides` with its `losos.hostName` line set to this name: in place,
    /// or before the closing brace when the file has none.
    pub fn write_into(&self, overrides: &str) -> String {
        let line = format!("  losos.hostName = \"{}\";", self.0);
        let mut lines: Vec<String> = overrides.lines().map(str::to_string).collect();
        match lines
            .iter()
            .position(|l| crate::overrides::Overrides(l).lookup("hostName").is_some())
        {
            Some(i) => lines[i] = line,
            None => match lines.iter().rposition(|l| l.trim() == "}") {
                Some(i) => lines.insert(i, line),
                None => lines.push(line),
            },
        }
        let mut out = lines.join("\n");
        if overrides.ends_with('\n') {
            out.push('\n');
        }
        out
    }

    /// The settings a mesh shares (`crate::autoprovision`): everything but
    /// the name, which stays each box's own. The stock name stands in for it.
    pub(crate) fn shared_view(overrides: &str) -> String {
        Self::stock().write_into(overrides)
    }

    /// The mesh's settings with this box's own name kept.
    pub(crate) fn keep_in(overrides: &str, own: &str) -> String {
        Self::read_from(own).write_into(overrides)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::overrides::{self, Overrides};
    use rand::SeedableRng;

    #[test]
    fn every_listed_word_makes_a_valid_short_name() {
        let words = Adjectives::listed();
        assert!(words.0.len() >= 100, "{} words", words.0.len());
        for w in &words.0 {
            assert!(w.bytes().all(|b| b.is_ascii_lowercase()), "{w}");
            assert!(w.len() <= 12, "{w}");
            let name = HostName::from_word(w);
            assert!(
                overrides::HostName::is_valid(&name.0) && name.is_picked(),
                "{name:?}"
            );
        }
        let mut sorted = words.0.clone();
        sorted.dedup();
        assert_eq!(sorted.len(), words.0.len(), "a word is listed twice");
    }

    #[test]
    fn a_pick_is_an_adjective_and_losos_and_never_the_name_given_up() {
        let mut rng = rand::rngs::StdRng::seed_from_u64(7);
        let first = HostName::pick(&mut rng);
        assert!(
            first.is_picked() && first.0.ends_with("-losos"),
            "{first:?}"
        );
        for _ in 0..500 {
            assert_ne!(first.pick_besides(&mut rng), first);
        }
    }

    #[test]
    fn only_a_drawn_name_counts_as_picked() {
        for name in [
            "losos",
            "kitchen",
            "calm",
            "calm-losos-2",
            "plum-losos",
            "Calm-losos",
        ] {
            assert!(!HostName(name.to_string()).is_picked(), "{name}");
        }
        assert!(HostName("calm-losos".to_string()).is_picked());
    }

    #[test]
    fn the_name_is_written_in_place_and_read_back() {
        let named = HostName("quiet-losos".to_string()).write_into(Overrides::shipped());
        assert_eq!(HostName::read_from(&named).0, "quiet-losos");
        assert_eq!(named.lines().count(), Overrides::shipped().lines().count());
        let bare = "{ ... }:\n{\n  losos.gpu.enable = false;\n}\n";
        let added = HostName("calm-losos".to_string()).write_into(bare);
        assert_eq!(
            added,
            "{ ... }:\n{\n  losos.gpu.enable = false;\n  losos.hostName = \"calm-losos\";\n}\n"
        );
    }

    #[test]
    fn a_mesh_shares_everything_but_the_name() {
        let mine = HostName("calm-losos".to_string()).write_into(Overrides::shipped());
        let theirs = HostName("quiet-losos".to_string())
            .write_into(&Overrides::shipped().replace("gpu.enable = false", "gpu.enable = true"));
        assert_eq!(HostName::shared_view(&mine), Overrides::shipped());
        let taken = HostName::keep_in(&theirs, &mine);
        assert_eq!(HostName::read_from(&taken).0, "calm-losos");
        assert!(taken.contains("gpu.enable = true"));
    }
}
