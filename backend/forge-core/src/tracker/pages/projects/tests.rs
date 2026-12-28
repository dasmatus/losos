use super::*;
use crate::tracker::sample::Sample;

fn tickets() -> Vec<Ticket> {
    let ticket = |id, project_id, category| {
        Sample::ticket(id)
            .with_project_id(project_id)
            .with_state(Sample::state(1, category))
            .with_assignee(Some("eva".into()))
    };
    [
        ticket(1, 1, Category::Started),
        ticket(2, 1, Category::Done),
        ticket(3, 1, Category::Backlog),
        ticket(4, 2, Category::Started),
    ]
    .into()
}

#[test]
fn a_project_counts_its_own_issues() {
    assert_eq!(
        Projects::counts(1, &tickets()),
        json!({ "total": 3, "open": 2, "started": 1 })
    );
    assert_eq!(Projects::assigned("eva", &tickets()), 3);
    assert_eq!(Projects::assigned("matus", &tickets()), 0);
}

#[test]
fn a_bot_is_given_nothing() {
    let user = |login: &str, is_bot| {
        User::build()
            .id(1)
            .login(login.into())
            .full_name("Eva N.".into())
            .email(String::new())
            .is_admin(false)
            .created(String::new())
            .is_bot(is_bot)
            .matrix_id(None)
            .done()
    };
    assert_eq!(
        Projects::people(&[user("eva", false), user("reviewer", true)]),
        [json!({ "login": "eva", "fullName": "Eva N." })]
    );
    assert_eq!(
        Projects::members(&[("eva".into(), Permission::Admin)]),
        [json!({ "login": "eva", "role": "admin" })]
    );
}
