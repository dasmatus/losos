use super::*;

fn read(json: &str) -> IssueFields {
    serde_json::from_str(json).unwrap()
}

#[test]
fn a_new_issue_names_its_project_and_a_title() {
    let none = read(r#"{"title":" "}"#);
    assert_eq!(
        none.project_key(),
        Err(Refusal::bad("Say which project the issue is in."))
    );
    assert_eq!(
        none.check_titled(),
        Err(Refusal::bad("An issue needs a title."))
    );
    assert!(read("{}").check_titled().is_err());
    let some = read(r#"{"project":"LOS","title":"Disk"}"#);
    assert_eq!(some.project_key(), Ok("LOS"));
    assert_eq!(some.check_titled(), Ok(()));
}

#[test]
fn a_reader_gives_words_and_nothing_else() {
    let asked = read(
        r#"{"project":"LOS","title":"Disk","body":"Full","repo":"eva/site","state":3,
            "priority":1,"assignee":"eva","due":null,"labels":["bug"],"addLabels":["docs"]}"#,
    );
    assert_eq!(asked.add_labels, ["docs"]);
    let words = asked.words_only();
    assert_eq!(words.title.as_deref(), Some("Disk"));
    assert_eq!(words.body.as_deref(), Some("Full"));
    assert_eq!(words.repo.as_deref(), Some("eva/site"));
    assert_eq!((words.state, words.priority), (None, None));
    assert!(words.assignee.is_kept() && words.due.is_kept());
    assert!(words.labels.is_none() && words.add_labels.is_empty());
}
