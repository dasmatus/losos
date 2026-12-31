use super::TagHandbook;
use serde_json::json;

fn shelf() -> tempfile::TempDir {
    let mut pages = vec![
        json!({ "title": "Hivemind", "path": "hivemind/", "passages": [
        { "heading": "", "id": "", "text": "Boxes on one network find each other." } ]}),
    ];
    pages.extend((0..400).map(|at| {
        json!({ "title": format!("Page {at}"), "path": "page/", "passages": [
            { "heading": "", "id": "", "text": "Rain in the garden." } ]})
    }));
    let folder = tempfile::tempdir().unwrap();
    let book = json!({ "pages": pages }).to_string();
    std::fs::write(folder.path().join("en.json"), book).unwrap();
    folder
}

#[test]
fn a_question_about_the_box_reads_its_handbook() {
    let shelf = shelf();
    let read = TagHandbook::in_folder(shelf.path(), "What is hivemind?", "sk");
    let told = read.under("You are Tag.");
    assert!(told.starts_with("You are Tag.\n"));
    assert!(told.contains("Boxes on one network find each other."));
    assert_eq!(read.links(), "Handbook: [Hivemind](/handbook/hivemind/)");
}

#[test]
fn any_other_question_is_asked_as_before() {
    let shelf = shelf();
    let read = TagHandbook::in_folder(shelf.path(), "What do I owe the plumber?", "en");
    assert!(read.is_empty() && read.links().is_empty());
    assert_eq!(read.under("You are Tag."), "You are Tag.");
}
