use crate::{Handbook, Language};
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::{format, vec};
use serde_json::{json, Value};

/// A handbook of three real subjects among many pages about nothing asked.
fn book() -> Handbook {
    let mut pages: Vec<Value> = (0..400)
        .map(|at| {
            json!({ "title": format!("Page {at}"), "path": format!("page-{at}/"), "passages": [
                { "heading": "", "id": "", "text": "Words about the weather and the garden." },
                { "heading": "More", "id": "more", "text": "The contract has a deadline here." },
            ]})
        })
        .collect();
    pages.extend([
        json!({ "title": "Backup and erase", "path": "manual/backup-and-erase/", "passages": [
            { "heading": "", "id": "", "text": "The box copies your files to a bucket every night." },
            { "heading": "Restoring", "id": "restoring", "text": "Open Settings and press Restore a backup." },
        ]}),
        json!({ "title": "Hivemind", "path": "in-depth/hivemind/", "passages": [
            { "heading": "", "id": "", "text": "Boxes on one network find each other." },
        ]}),
        json!({ "title": "Long", "path": "long/", "passages": [
            { "heading": "Salmon", "id": "salmon", "text": "salmon ".repeat(300) },
            { "heading": "Salmon", "id": "salmon", "text": "salmon ".repeat(100) },
        ]}),
    ]);
    Handbook::read(json!({ "pages": pages }).to_string().as_bytes()).unwrap()
}

fn places(question: &str) -> Vec<String> {
    book()
        .find(question, Language::English)
        .map_or_default(|found| {
            found
                .parts()
                .iter()
                .map(|part| part.href().clone())
                .collect()
        })
}

#[test]
fn the_page_about_it_comes_first() {
    assert_eq!(
        places("How do I back up my box?")[0],
        "/handbook/manual/backup-and-erase/"
    );
    assert_eq!(
        places("how do I restore a backup")[0],
        "/handbook/manual/backup-and-erase/#restoring"
    );
}

#[test]
fn a_page_named_by_one_word_is_found() {
    assert_eq!(
        places("What is hivemind?"),
        ["/handbook/in-depth/hivemind/"]
    );
}

#[test]
fn a_question_about_something_else_finds_nothing() {
    for question in [
        "",
        "Summarise this",
        "What is the deadline?",
        "What does the plumber charge?",
        "LosOS cache on Render and paths on Neon",
    ] {
        assert_eq!(places(question), Vec::<String>::new(), "{question}");
    }
}

#[test]
fn the_parts_stay_short() {
    let found = book().find("salmon in the box", Language::English);
    let parts = found.map_or_default(|found| found.parts().clone());
    let letters: usize = parts.iter().map(|part| part.text().chars().count()).sum();
    assert!(letters <= 1800, "{letters}");
}

#[test]
fn a_question_in_another_language_is_answered_from_that_one() {
    let open = |language: Language| {
        (language == Language::Slovak).then(|| {
            json!({ "pages": [
                { "title": "Zabudnuté heslo", "path": "sk/heslo/", "passages": [
                    { "heading": "", "id": "", "text": "Otvorte box s kódom na obnovu." } ]},
                { "title": "Pošta", "path": "sk/posta/", "passages": vec![
                    json!({ "heading": "", "id": "", "text": "Listy." }); 60 ]},
            ]})
            .to_string()
            .into_bytes()
        })
    };
    let found = Handbook::first("Zabudol som heslo", Language::English, open).unwrap();
    assert_eq!(found.parts()[0].href(), "/handbook/sk/heslo/");
    assert_eq!(found.language(), Language::Slovak);
    assert!(Handbook::first("Zabudol som heslo", Language::English, |_| None).is_none());
}
