use super::*;
use crate::wiki::sample::Sample;
use alloc::format;
use alloc::string::ToString;
use serde_json::json;

#[test]
fn two_characters_are_needed() {
    assert_eq!(Search::of(" a "), None);
    assert_eq!(Search::of(""), None);
    assert_eq!(Search::of(" éa ").unwrap().words(), "éa");
}

#[test]
fn titles_come_first_and_a_page_is_found_once() {
    let repo = Sample::repo();
    let files = ["Water-plan.md", "Home.md", "_Sidebar.md"];
    let files = files.map(|path| (path.to_string(), "aa".to_string(), 5));
    let pages = Pages::among(files.to_vec());
    let lines = [
        ("Water-plan.md", 1),
        ("_Sidebar.md", 1),
        ("Home.md", 2),
        ("Home.md", 9),
    ];
    let lines = lines.map(|(path, line)| (path.to_string(), line, "  Water it. ".to_string()));
    let hits = Search::of("water")
        .unwrap()
        .hits(Site::of(&repo), &pages, &lines);
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0]["title"], "Water plan");
    assert_eq!(hits[0]["line"], Value::Null);
    assert_eq!(
        hits[1],
        json!({
            "owner": "Eva",
            "repo": "Garden",
            "page": "Home",
            "title": "Home",
            "line": 2,
            "text": "Water it.",
            "html_url": "/wiki/Eva/Garden/Home",
        })
    );
}

#[test]
fn lines_stop_at_the_most_a_search_answers_with() {
    let repo = Sample::repo();
    let line = |number: usize| (format!("p{number}.md"), 1, "water".to_string());
    let lines: Vec<_> = (0..80).map(line).collect();
    let found = Search::of("water").unwrap();
    let hits = found.hits(Site::of(&repo), &Pages::default(), &lines);
    assert_eq!(hits.len(), Search::most_hits());
}

#[test]
fn a_long_line_is_cut() {
    assert_eq!(Search::snippet(" short "), "short");
    let cut = Search::snippet(&"é".repeat(201));
    assert_eq!(cut, "é".repeat(200) + "…");
}
