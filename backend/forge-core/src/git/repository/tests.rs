use super::Repository;

#[test]
fn an_empty_answer_is_none() {
    assert_eq!(Repository::answer("main\n").as_deref(), Some("main"));
    assert_eq!(Repository::answer(" \n"), None);
}

#[test]
fn a_failure_names_the_command_and_says_why() {
    assert_eq!(
        Repository::failure("log", "fatal: bad object\n"),
        "git log failed: fatal: bad object"
    );
}
