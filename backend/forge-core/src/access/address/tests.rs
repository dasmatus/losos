use super::*;

#[test]
fn a_clone_address_names_a_repository_or_its_wiki() {
    let at = |repo| Address::parse("matus", repo).map(|a| (a.name, a.wiki));
    assert_eq!(at("notes"), Some(("notes", false)));
    assert_eq!(at("notes.git"), Some(("notes", false)));
    assert_eq!(at("notes.wiki.git"), Some(("notes", true)));
    assert_eq!(at("notes.wiki"), Some(("notes", true)));
    assert_eq!(at("..git"), None);
    assert_eq!(Address::parse("api", "notes"), None);
}
