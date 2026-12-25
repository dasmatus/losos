use losos_editor_core::{Language, Severity};

use super::Written;
use crate::{tex::Commands, Keys, Sheet, Table, Tex};

#[test]
fn every_description_and_sentence_has_a_key() {
    let keys = Keys::all();
    let texts = ["=|", "=SUM(|", "=Qty |"].map(Written::in_sheet);
    let tex = ["\\|", "\\begin{|}"].map(Written::in_tex);
    let offers = texts.into_iter().chain(tex).flatten();
    for offer in offers.flat_map(|offers| offers.offers().clone()) {
        let known = offer.about().as_ref().is_none_or(|key| keys.contains(key));
        assert!(known, "{offer:?}");
    }
}

#[test]
fn every_offered_command_and_environment_is_drawn() {
    for command in Commands::read().all() {
        let written = command.shape().replace(command.draws(), "");
        // One of them only stands before a relation, and one names another.
        let whole = match command.name().as_str() {
            "\\not" => "\\not =".into(),
            "\\begin" => continue,
            "\\textcolor" => "\\textcolor{red}{x}".into(),
            "\\sqrt[n]" => "\\sqrt[3]{x}".into(),
            _ => written,
        };
        assert_eq!(Tex::new(whole.clone()).flaws(), [], "{whole}");
    }
    for name in Written::names(Written::in_tex("\\begin{|}")) {
        let whole = Commands::read()
            .named(&name)
            .expect("an environment")
            .shape();
        assert_eq!(Tex::new(whole.clone()).flaws(), [], "{whole}");
    }
}

#[test]
fn every_offered_function_is_one_the_box_knows() {
    for offer in Written::in_sheet("=|").expect("suggestions").offers() {
        if !offer.shape().ends_with(')') {
            continue;
        }
        let mut whole = alloc::format!("={}", offer.snippet());
        for hole in 1..4 {
            whole = whole.replace(&alloc::format!("${{{hole}}}"), "1");
        }
        let flaws = Sheet::new(whole.clone(), Table::default()).flaws();
        assert!(
            flaws.iter().all(|flaw| flaw.severity() != Severity::Error),
            "{whole}"
        );
        assert_eq!(
            losos_sheets_core::Formula::parse(&whole).err(),
            None,
            "{whole}"
        );
    }
}
