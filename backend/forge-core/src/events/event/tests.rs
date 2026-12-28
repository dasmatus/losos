use super::*;
use crate::records::Visibility;
use serde_json::json;

fn repo() -> Repo {
    Repo::build()
        .id(1)
        .owner_id(1)
        .owner("matus".into())
        .name("site".into())
        .description(String::new())
        .private(true)
        .visibility(Visibility::Private)
        .default_branch("main".into())
        .fork_of(None)
        .created(String::new())
        .updated(String::new())
        .chat_room(Some("!room:mattbox.local".into()))
        .done()
}

#[test]
fn an_issue_event_is_the_shape_the_rooms_read() {
    let e = Event::Issue {
        action: "closed".into(),
        owner: "matus".into(),
        repo: "site".into(),
        private: true,
        number: 12,
        key: Some("SIT-12".into()),
        title: "Fix the header".into(),
        author: "eva".into(),
        chat_room: None,
    };
    assert_eq!(
        e.to_json(),
        json!({"kind": "issue", "action": "closed", "owner": "matus", "repo": "site",
               "private": true, "number": 12, "key": "SIT-12", "title": "Fix the header",
               "author": "eva", "chatRoom": null})
    );
}

#[test]
fn a_push_is_an_event_and_a_deletion_is_not() {
    let head = "a".repeat(40);
    let none = CommitId::none();
    let push = Event::push(&repo(), "matus", "refs/heads/main", none, &head).unwrap();
    assert_eq!(
        push.to_json(),
        json!({"kind": "push", "owner": "matus", "repo": "site", "private": true,
               "ref": "refs/heads/main", "before": none, "after": head,
               "pusher": "matus", "chatRoom": "!room:mattbox.local"})
    );
    let gone = Event::push(&repo(), "matus", "refs/heads/old", &head, none);
    assert_eq!(gone, None);
}

#[test]
fn only_a_finished_check_is_an_event() {
    let status = |state: State| Event::status(&repo(), "abc", "CI / build", state, "Done");
    assert_eq!(status(State::Pending), None);
    assert_eq!(status(State::Running), None);
    let done = status(State::Failure).unwrap().to_json();
    assert_eq!(done["kind"], "status");
    assert_eq!(done["context"], "CI / build");
}

#[test]
fn a_pull_request_event_spreads_the_request_out() {
    let pr = PullRequest {
        number: 4,
        title: "Fix".into(),
        head_ref: "refs/heads/fix".into(),
        head_sha: "abc".into(),
        base_ref: "refs/heads/main".into(),
        author: "eva".into(),
        actor: "matus".into(),
    };
    assert_eq!(
        Event::pull_request("merged", &repo(), pr).to_json(),
        json!({"kind": "pull_request", "action": "merged", "owner": "matus", "repo": "site",
               "private": true, "number": 4, "title": "Fix", "headRef": "refs/heads/fix",
               "headSha": "abc", "baseRef": "refs/heads/main", "author": "eva",
               "actor": "matus", "chatRoom": "!room:mattbox.local"})
    );
}
