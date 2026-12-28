use super::*;

fn read(json: &str) -> ProjectFields {
    serde_json::from_str(json).unwrap()
}

#[test]
fn a_new_project_has_a_name_before_anything_else() {
    let name = |json: &str| read(json).new_name().map(String::from);
    let no_name = Refusal::bad("A project needs a name of up to 80 characters.");
    assert_eq!(name(r#"{"name":" Garden "}"#), Ok("Garden".into()));
    assert_eq!(name(r#"{"color":"red"}"#), Err(no_name));
    assert_eq!(
        name(r#"{"name":"Garden","color":"red","visibility":"public"}"#),
        Err(Refusal::bad("A colour is #rrggbb."))
    );
    assert_eq!(
        name(r#"{"name":"Garden","visibility":"public"}"#),
        Err(Refusal::bad("A project is private or internal."))
    );
}

#[test]
fn a_change_is_held_to_the_name_as_sent() {
    assert_eq!(read("{}").check_edit(), Ok(()));
    assert!(read(r#"{"name":" "}"#).check_edit().is_err());
    let padded = ProjectFields {
        name: Some("x".repeat(80) + " "),
        ..ProjectFields::default()
    };
    assert!(padded.new_name().is_ok());
    assert!(padded.check_edit().is_err());
    let edit = read(r#"{"name":" Yard ","archived":true}"#);
    let edit = edit.edit(Patch::Set(4));
    assert_eq!((edit.name(), edit.archived()), (Some("Yard"), Some(true)));
    assert_eq!((edit.color(), edit.lead()), (None, &Patch::Set(4)));
}

#[test]
fn a_key_and_a_repository_are_optional() {
    assert_eq!(read(r#"{"key":" "}"#).new_key(), Ok(None));
    assert_eq!(read(r#"{"key":" gar "}"#).new_key(), Ok(Some("GAR".into())));
    assert_eq!(
        read(r#"{"key":"1x"}"#).new_key(),
        Err(Refusal::bad(
            "A key is 2 to 6 letters or digits, a letter first."
        ))
    );
    assert_eq!(read(r#"{"repo":""}"#).new_repo(), Ok(None));
    assert_eq!(
        read(r#"{"repo":"eva/site"}"#).new_repo(),
        Ok(Some(("eva", "site")))
    );
    assert!(read(r#"{"repo":"site"}"#).new_repo().is_err());
}
