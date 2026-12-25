use super::*;
use Permission::{Admin, None, Read, Write};

#[test]
fn what_cannot_be_read_is_not_there() {
    assert_eq!(
        Rights::project(None, Admin),
        Err(Refusal::missing("project"))
    );
    assert_eq!(Rights::issue(None, Read), Err(Refusal::missing("issue")));
    assert_eq!(
        Rights::comment(None, true),
        Err(Refusal::missing("comment"))
    );
    assert_eq!(
        Rights::sees(Read, Write, "label"),
        Err(Refusal::missing("label"))
    );
}

#[test]
fn a_reader_reads_and_a_writer_does_not_run_the_project() {
    let said = |asked: Result<(), Refusal>| asked.unwrap_err().into_message();
    assert_eq!(Rights::project(Read, Read), Ok(()));
    assert_eq!(
        said(Rights::project(Read, Write)),
        "You may read this project but not change it."
    );
    assert_eq!(
        said(Rights::project(Write, Admin)),
        "Only the project's administrators may do this."
    );
    assert_eq!(
        said(Rights::issue(Write, Admin)),
        "You may read this issue but not change it."
    );
    assert_eq!(Rights::workflow(Write).unwrap_err().status(), 403);
    assert_eq!(Rights::link(Admin), Ok(()));
}

#[test]
fn a_comment_is_its_writers_and_the_administrators() {
    assert_eq!(Rights::comment(Read, true), Ok(()));
    assert_eq!(Rights::comment(Admin, false), Ok(()));
    assert_eq!(Rights::comment(Write, false).unwrap_err().status(), 403);
}
