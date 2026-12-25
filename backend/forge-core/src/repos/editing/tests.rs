use super::*;
use crate::repos::sample::Sample;

struct Asked;

impl Asked {
    fn read(text: &str) -> EditRepo {
        serde_json::from_str(text).unwrap()
    }
}

#[test]
fn a_name_is_new_only_when_it_differs() {
    let repo = Sample::repo("matus", "garden");
    let named = |text| {
        Asked::read(text)
            .new_name(&repo)
            .map(|name| name.map(String::from))
    };
    assert_eq!(named("{}"), Ok(None));
    assert_eq!(named(r#"{"name":" garden "}"#), Ok(None));
    assert_eq!(named(r#"{"name":"Garden"}"#), Ok(Some("Garden".into())));
    assert_eq!(named(r#"{"name":"garden.git"}"#).unwrap_err().status(), 422);
}

#[test]
fn a_room_is_set_taken_away_or_left_alone() {
    let room = |text| {
        let asked = Asked::read(text);
        let found = asked.room(|id| id.starts_with('!'));
        found.map(|room| room.map(|id| id.map(String::from)))
    };
    assert_eq!(room("{}"), Ok(None));
    assert_eq!(room(r#"{"chat_room":" "}"#), Ok(Some(None)));
    assert_eq!(
        room(r#"{"chat_room":"!a:b"}"#),
        Ok(Some(Some("!a:b".into())))
    );
    assert_eq!(
        *room(r#"{"chat_room":"a"}"#).unwrap_err().message(),
        "That is not a chat room's ID."
    );
}

#[test]
fn the_default_branch_is_one_there_is() {
    let refs = Ref::parse_list("aa refs/heads/main\nbb refs/tags/v1\n");
    assert!(EditRepo::has_branch(&refs, "main").is_ok());
    assert_eq!(
        *EditRepo::has_branch(&refs, "v1").unwrap_err().message(),
        "There is no branch v1."
    );
    assert_eq!(
        Asked::read(r#"{"default_branch":" main "}"#).branch(),
        Ok(Some("main"))
    );
    assert!(Asked::read(r#"{"default_branch":"-f"}"#).branch().is_err());
}
