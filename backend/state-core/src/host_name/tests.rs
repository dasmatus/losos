use super::adjectives::Adjectives;
use super::*;
use crate::overrides::{self, Overrides};
use alloc::collections::BTreeSet;

mod clash;

#[test]
fn every_listed_word_makes_a_valid_short_name() {
    let words = Adjectives::listed();
    assert!(words.value().len() >= 100, "{} words", words.value().len());
    for word in words.value() {
        assert!(word.bytes().all(|byte| byte.is_ascii_lowercase()), "{word}");
        assert!(word.len() <= 12, "{word}");
        let name = HostName::from_word(word);
        assert!(
            overrides::HostName::is_valid(&name.0) && name.is_picked(),
            "{name:?}"
        );
    }
    let distinct: BTreeSet<_> = words.value().iter().collect();
    assert_eq!(
        distinct.len(),
        words.value().len(),
        "a word is listed twice"
    );
}

#[test]
fn a_pick_is_an_adjective_and_losos_and_never_the_name_given_up() {
    let first = HostName::pick(7);
    assert!(
        first.is_picked() && first.0.ends_with("-losos"),
        "{first:?}"
    );
    for draw in (0..500).chain([u64::MAX]) {
        let next = first.pick_besides(draw);
        assert_ne!(next, first);
        assert!(next.is_picked(), "{next:?}");
    }
}

#[test]
fn every_word_but_the_one_given_up_can_be_drawn() {
    let listed = Adjectives::listed().value().len();
    let drawn = |from: &HostName| {
        let names: BTreeSet<_> = (0..500).map(|draw| from.pick_besides(draw).0).collect();
        names.len()
    };
    assert_eq!(drawn(&HostName::stock()), listed);
    assert_eq!(drawn(&HostName("calm-losos".to_string())), listed - 1);
    assert_eq!(Adjectives::listed().without(|_| true).drawn(3), None);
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
