use super::*;

#[test]
fn a_comment_says_something() {
    let text = |body: &str| CommentText { body: body.into() };
    assert_eq!(
        text(" \n").check_new(),
        Err(Refusal::bad("Write something first."))
    );
    assert_eq!(
        text("").check_edit(),
        Err(Refusal::bad("A comment cannot be empty."))
    );
    assert_eq!(text(&"x".repeat(100_000)).check_new(), Ok(()));
    let long = text(&"x".repeat(100_001));
    assert_eq!(
        long.check_new(),
        Err(Refusal::bad("The comment is too long."))
    );
    assert_eq!(long.check_edit(), Ok(()));
}
