use alloc::{format, string::String, sync::Arc, vec::Vec};

use losos_editor_core::Language;
use losos_state_core::{options::OptionsDoc, overrides::Body};

use super::Cursor;
use crate::{NixFile, Reach};

fn document() -> Arc<OptionsDoc> {
    let text = include_str!("../../../../admin-ui/app/tests/fixtures/options.json");
    Arc::new(OptionsDoc::parse(text).expect("the document"))
}

fn overrides(lines: &str) -> String {
    format!("{{ ... }}:\n\n{{\n{lines}\n}}\n")
}

fn offered(lines: &str) -> (Vec<String>, String) {
    let (text, at) = Cursor::cut(&overrides(lines));
    let file = NixFile::new(document(), text.clone(), Reach::Whole);
    Cursor::offered(&file, &text, at)
}

fn flaws(text: &str) -> Vec<(String, String)> {
    let file = NixFile::new(document(), text.into(), Reach::Whole);
    Cursor::flaws(&file, text)
}

fn flaw(lines: &str) -> (String, String) {
    let found = flaws(&overrides(lines));
    assert_eq!(found.len(), 1, "{lines}: {found:?}");
    found.into_iter().next().expect("one")
}

#[test]
fn a_name_is_offered_from_the_options_the_box_has() {
    let (names, over) = offered("  losos.clu|");
    assert_eq!(over, "losos.clu");
    assert!(names.contains(&"losos.cluster.enable".into()));
    // Set by the installer, hidden, or without an editor.
    assert!(!names.contains(&"losos.access.gpgKeys".into()));
    assert!(!names.contains(&"losos.assistant.contextTokens".into()));
}

#[test]
fn an_option_set_already_is_not_offered_again() {
    let (names, _) = offered("  losos.hostName = \"a\";\n  |");
    assert!(names.len() > 100);
    assert!(!names.contains(&"losos.hostName".into()));
    let (names, over) = offered("  losos.host|Name = \"a\";");
    assert_eq!(over, "losos.hostName");
    assert!(names.contains(&"losos.hostName".into()));
}

#[test]
fn a_new_setting_is_written_with_its_default() {
    let (text, at) = Cursor::cut(&overrides("  |"));
    let offers = NixFile::new(document(), text, Reach::Whole)
        .offers(at)
        .expect("names");
    let snippet = |name: &str| {
        let offer = offers.offers().iter().find(|offer| offer.name() == name);
        offer.expect("offered").snippet().clone()
    };
    assert_eq!(
        snippet("losos.hostName"),
        "losos.hostName = \"${1:losos}\";"
    );
    assert_eq!(
        snippet("losos.cluster.enable"),
        "losos.cluster.enable = ${1:false};"
    );
    let rating = "losos.chat.gifs.giphy.rating";
    assert_eq!(snippet(rating), format!("{rating} = \"${{1}}\";"));
}

#[test]
fn a_value_is_offered_by_the_kind_of_its_option() {
    let (names, _) = offered("  losos.cluster.enable = |");
    assert_eq!(names, ["false", "true"]);
    let (names, over) = offered("  losos.cluster.enable = tr|;");
    assert_eq!((names.len(), over.as_str()), (2, "tr"));
    let (names, _) = offered("  losos.chat.gifs.giphy.rating = |;");
    assert_eq!(names, ["\"g\"", "\"pg\"", "\"pg-13\"", "\"r\""]);
    let (names, over) = offered("  losos.chat.gifs.giphy.rating = \"p|\";");
    assert_eq!(names, ["g", "pg", "pg-13", "r"]);
    assert_eq!(over, "p");
}

#[test]
fn nothing_is_offered_in_a_comment_or_after_a_value() {
    assert_eq!(offered("  # losos.|").0.len(), 0);
    assert_eq!(offered("  losos.cluster.enable = true |").0.len(), 0);
}

#[test]
fn a_name_tells_its_type_default_and_description() {
    let (text, at) = Cursor::cut(&overrides("  losos.cluster.en|able = true;"));
    let file = NixFile::new(document(), text, Reach::Part);
    let hover = file.hover(at).expect("a hover");
    assert_eq!(hover.shape(), "losos.cluster.enable: boolean = false");
    assert!(hover.about().as_ref().is_some_and(|about| about.len() > 20));
}

#[test]
fn each_mistake_is_named_at_its_place() {
    let cases = [
        ("losos.hostname = \"a\";", "unknown", "losos.hostname"),
        (
            "losos.access.gpgKeys = [ ];",
            "fixed",
            "losos.access.gpgKeys",
        ),
        ("losos.cluster.enable = \"yes\";", "bool", "\"yes\""),
        ("losos.hostName = box;", "text", "box"),
        ("losos.hostName = \"box;", "quote", "\"box;"),
        ("losos.hostName = \"${x}\";", "interpolation", "\"${x}\""),
        ("losos.hostName = \"a\"", "semicolon", "\"a\""),
        ("losos.hostName", "equals", "losos.hostName"),
        ("losos.hostName = ;", "value", "losos.hostName"),
        ("services.x = 1;", "statement", "services.x"),
        ("losos.cluster.enable =\n true;", "lines", ""),
    ];
    for (line, name, under) in cases {
        let (key, letters) = flaw(line);
        assert_eq!(key, format!("settingsHelp.nix.{name}"), "{line}");
        assert!(under.is_empty() || letters == under, "{line}: {letters}");
    }
}

#[test]
fn a_forgotten_semicolon_spoils_one_setting() {
    let lines = "losos.hostName = \"a\"\nlosos.cluster.enable = true;";
    assert_eq!(
        flaw(lines),
        ("settingsHelp.nix.semicolon".into(), "\"a\"".into())
    );
}

#[test]
fn a_setting_written_twice_is_refused_by_nix() {
    let lines = "losos.hostName = \"a\";\nlosos.hostName = \"b\";";
    assert_eq!(flaw(lines).0, "settingsHelp.nix.twice");
}

/// What the box would refuse always has a mistake, wherever it is cut off.
#[test]
fn a_text_without_mistakes_is_one_the_box_takes() {
    let document = document();
    let whole =
        "{ ... }:\n# é \"\n{ losos.hostName = \"a;}\"; # x\n  losos.cluster.enable = true;\n}\n";
    assert_eq!(flaws(whole).len(), 0, "{:?}", flaws(whole));
    let ends = whole.char_indices().map(|(end, _)| &whole[..end]);
    let others = [
        "{ }",
        "_: { }",
        "losos.hostName = \"a\";",
        "{ /* */ }",
        "{ } x",
        "{ { }",
    ];
    for text in ends.chain(others) {
        let taken = Body::new(text).check_shape().is_ok() && document.check_body(text).is_ok();
        assert_eq!(flaws(text).is_empty(), taken, "{text}");
    }
}

#[test]
fn another_nix_file_is_helped_with_and_not_judged() {
    let text = "{ pkgs, ... }: { losos.cluster.enable = pkgs; environment.x = 1; }";
    let file = NixFile::new(document(), text.into(), Reach::Part);
    assert_eq!(file.flaws().len(), 0);
    let at = text.find("cluster").expect("a name");
    assert!(file.hover(at).is_some());
}
