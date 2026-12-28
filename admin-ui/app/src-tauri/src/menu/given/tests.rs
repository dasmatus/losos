use super::*;
use serde_json::json;

#[test]
fn the_sidebars_places_are_read_with_what_they_fold_away() {
    let page = |label: &str, to: &str, children: Value| json!({ "label": label, "to": to, "children": children });
    let mesh = page(
        "Mesh",
        "/mesh",
        json!([page("Market", "/market", json!([]))]),
    );
    let actions = json!([{ "id": "bold", "title": "Bold" }]);
    let given =
        Given::read(&json!({ "pages": [mesh], "app": { "name": "Office", "actions": actions } }));
    assert_eq!(given.pages()[0].label(), "Mesh");
    assert_eq!(given.pages()[0].children()[0].to(), "/market");
    let bold = &given.app().actions()[0];
    assert_eq!(given.app().name(), "Office");
    assert_eq!(
        (bold.id().as_str(), bold.title().as_str()),
        ("bold", "Bold")
    );
}

#[test]
fn a_place_off_the_box_is_left_out() {
    for to in [
        "https://elsewhere.example",
        "//elsewhere.example",
        "/\\elsewhere",
        "javascript:1",
        "",
    ] {
        let given = Given::read(&json!({ "pages": [{ "label": "Away", "to": to }] }));
        assert_eq!(given, Given::default(), "{to}");
    }
}

#[test]
fn a_page_cannot_fill_the_menu_bar() {
    let pages = vec![json!({ "label": "x\n".repeat(900), "to": "/" }); 900];
    let given = Given::read(&json!({ "pages": pages }));
    assert_eq!(
        (given.pages().len(), given.pages()[0].label().len()),
        (40, 80)
    );
    assert_eq!(Given::read(&json!("nonsense")), Given::default());
}
